// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};

pub const FASTER: f64 = 1.25;
pub const GPU_PROBE_SECONDS: u64 = 300;
pub const CPU_PROBE_SECONDS: u64 = 120;
pub const GPU_PROBE_VISITS: i64 = 400;
pub const CPU_PROBE_VISITS: i64 = 64;

pub const TUNING_MSG: &str = "Tuning the graphics card for Go, once, about a minute. You can play: the processor answers meanwhile.";
pub const TUNING_WAIT_MSG: &str = "Tuning the graphics card for Go, once, about a minute. The computer's moves and the analysis wait for it.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Want {
    Auto,
    Cpu,
    OpenCl,
}

fn parse_want(s: &str) -> Option<Want> {
    match s.trim().to_ascii_lowercase().as_str() {
        "cpu" | "processor" => Some(Want::Cpu),
        "opencl" | "gpu" => Some(Want::OpenCl),
        "auto" | "" => Some(Want::Auto),
        _ => None,
    }
}

pub fn want_from(env: Option<&str>, setting: Option<&str>) -> (Want, &'static str) {
    if let Some(w) = env.and_then(parse_want).filter(|w| *w != Want::Auto) {
        return (w, "GO_KATAGO_BUILD");
    }
    if let Some(w) = setting.and_then(parse_want).filter(|w| *w != Want::Auto) {
        return (w, "Settings -> Engine files");
    }
    (Want::Auto, "")
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct ProbeResult {
    pub key: String,
    pub opencl_ok: bool,
    pub device: String,
    pub start_s: f64,
    pub tuned_now: bool,
    pub gpu_vps: f64,
    pub cpu_vps: f64,
    pub error: String,
    pub when: u64,
}

impl ProbeResult {
    pub fn to_json(&self) -> Value {
        json!({
            "opencl_ok": self.opencl_ok, "device": self.device, "start_s": round1(self.start_s), "tuned_now": self.tuned_now,
            "gpu_visits_per_s": round1(self.gpu_vps), "cpu_visits_per_s": round1(self.cpu_vps), "error": self.error, "when": self.when,
        })
    }

    pub fn from_json(key: &str, v: &Value) -> Option<ProbeResult> {
        let o = v.as_object()?;
        let f = |k: &str| o.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        let s = |k: &str| o.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        Some(ProbeResult {
            key: key.to_string(),
            opencl_ok: o.get("opencl_ok").and_then(Value::as_bool)?,
            device: s("device"),
            start_s: f("start_s"),
            tuned_now: o.get("tuned_now").and_then(Value::as_bool).unwrap_or(false),
            gpu_vps: f("gpu_visits_per_s"),
            cpu_vps: f("cpu_visits_per_s"),
            error: s("error"),
            when: o.get("when").and_then(Value::as_u64).unwrap_or(0),
        })
    }

    pub fn gpu_better(&self) -> bool {
        self.opencl_ok && self.gpu_vps > 0.0 && (self.cpu_vps <= 0.0 || self.gpu_vps >= FASTER * self.cpu_vps)
    }

    pub fn summary(&self) -> String {
        if !self.opencl_ok {
            let e = if self.error.is_empty() { "no answer".to_string() } else { self.error.clone() };
            let e = if e.chars().count() > 120 { format!("{}...", e.chars().take(120).collect::<String>()) } else { e };
            return format!("the graphics card failed its test ({e})");
        }
        let dev = if self.device.is_empty() { "the graphics card".to_string() } else { self.device.clone() };
        if self.cpu_vps > 0.0 {
            format!("{dev}: {:.0} visits/s, the processor {:.0}", self.gpu_vps, self.cpu_vps)
        } else {
            format!("{dev}: {:.0} visits/s (the processor was not timed)", self.gpu_vps)
        }
    }
}

fn round1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Build {
    Cpu,
    OpenCl,
    CpuWhileProbing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub build: Build,
    pub why: String,
}

#[derive(Clone, Debug, Default)]
pub struct Facts {
    pub want: Option<(Want, &'static str)>,
    pub gpu_exe: bool,
    pub cpu_exe: bool,
    pub opencl_dll: bool,
    pub cached: Option<ProbeResult>,
    pub tuned: bool,
    pub cpu_kind: &'static str,
}

pub fn decide(f: &Facts) -> Decision {
    let d = |build: Build, why: String| Decision { build, why };
    let cpu = format!("processor ({})", if f.cpu_kind.is_empty() { "CPU build" } else { f.cpu_kind });
    let (want, from) = f.want.unwrap_or((Want::Auto, ""));
    match want {
        Want::Cpu => return d(Build::Cpu, format!("{cpu}: {from} says cpu")),
        Want::OpenCl if f.gpu_exe => return d(Build::OpenCl, format!("graphics card (OpenCL): {from} says opencl")),
        Want::OpenCl => return d(Build::Cpu, format!("{cpu}: {from} says opencl, but THU\\katago\\katago.exe is not in this folder")),
        Want::Auto => {}
    }
    if !f.gpu_exe {
        return d(Build::Cpu, format!("{cpu}: the OpenCL build THU\\katago\\katago.exe is not in this folder"));
    }
    if !f.opencl_dll {
        return d(Build::Cpu, format!("{cpu}: no graphics driver with OpenCL (System32\\OpenCL.dll is missing)"));
    }
    if !f.cpu_exe {
        return d(Build::OpenCl, "graphics card (OpenCL): the CPU build is not in this folder".into());
    }
    match &f.cached {
        Some(r) if r.gpu_better() && f.tuned => d(Build::OpenCl, format!("graphics card (OpenCL), tested: {}", r.summary())),
        Some(r) if r.gpu_better() => d(Build::CpuWhileProbing, format!("{cpu} for now: the card's tuning file is gone, so it is tuned again in the background")),
        Some(r) if !r.opencl_ok => d(Build::Cpu, format!("{cpu}: {} (it is tested again after a new graphics driver, or when katago_gpu.json is deleted; Settings -> Engine files -> Graphics card forces it)", r.summary())),
        Some(r) => d(Build::Cpu, format!("{cpu}: the graphics card is not clearly faster ({})", r.summary())),
        None => d(Build::CpuWhileProbing, format!("{cpu} for now: the graphics card is tested once in the background (about a minute)")),
    }
}

pub fn local_dir() -> PathBuf {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = env("XDG_DATA_HOME").or_else(|| env("LOCALAPPDATA")).unwrap_or_else(|| env("HOME").unwrap_or_default().join(".local").join("share"));
    base.join("sgw").join("go")
}

pub fn katago_home() -> PathBuf {
    local_dir().join("katago")
}

pub fn cache_path() -> PathBuf {
    local_dir().join("katago_gpu.json")
}

pub fn tuned_in(home: &Path) -> bool {
    std::fs::read_dir(home.join("opencltuning")).is_ok_and(|rd| {
        rd.flatten().any(|e| {
            let n = e.file_name().to_string_lossy().to_lowercase();
            n.starts_with("tune") && n.ends_with(".txt")
        })
    })
}

pub fn opencl_dll() -> PathBuf {
    let sys = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    sys.join("System32").join("OpenCL.dll")
}

fn stamp(p: &Path) -> Option<String> {
    let md = std::fs::metadata(p).ok()?;
    let mtime = md.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    Some(format!("{}|{}", md.len(), mtime))
}

pub fn cache_key(gpu_exe: &Path, dll: &Path) -> Option<String> {
    let real = std::fs::canonicalize(gpu_exe).unwrap_or_else(|_| gpu_exe.to_path_buf());
    Some(format!("{}|{}|{}", real.display(), stamp(&real)?, stamp(dll).unwrap_or_else(|| "-".into())))
}

pub fn load_cache(path: &Path) -> Map<String, Value> {
    std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| v.as_object().cloned()).unwrap_or_default()
}

pub fn cached(path: &Path, key: &str) -> Option<ProbeResult> {
    load_cache(path).get(key).and_then(|v| ProbeResult::from_json(key, v))
}

pub fn save(path: &Path, r: &ProbeResult) {
    let mut m = load_cache(path);
    m.insert(r.key.clone(), r.to_json());
    let _ = (|| -> std::io::Result<()> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(&Value::Object(m)).unwrap_or_default())?;
        std::fs::rename(&tmp, path)
    })();
}

pub fn forget(path: &Path) {
    let _ = std::fs::remove_file(path);
    if let Ok(mut p) = PROBE.lock() {
        if !p.running {
            p.started = false;
        }
    }
}

pub fn facts_here(gpu: Option<&Path>, cpu: Option<&Path>, setting: Option<&str>) -> Facts {
    let env = std::env::var("GO_KATAGO_BUILD").ok();
    let (want, from) = want_from(env.as_deref(), setting);
    let dll = opencl_dll();
    let gpu = gpu.filter(|p| p.is_file());
    let cpu_kind = match cpu {
        Some(p) if p.file_name().is_some_and(|n| n.to_string_lossy().contains("noavx2")) => "SSE2, no AVX2",
        Some(_) if cfg!(windows) => "AVX2",
        _ => "",
    };
    Facts {
        want: Some((want, from)),
        gpu_exe: gpu.is_some(),
        cpu_exe: cpu.is_some_and(|p| p.is_file()),
        opencl_dll: dll.is_file(),
        cached: gpu.and_then(|g| cache_key(g, &dll)).and_then(|k| cached(&cache_path(), &k)),
        tuned: tuned_in(Path::new(&crate::engine::data_dir())),
        cpu_kind,
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Measure {
    pub start_s: f64,
    pub vps: f64,
    pub device: String,
    pub tuned_now: bool,
}

pub fn read_stderr_line(l: &str, m: &mut Measure) {
    if let Some(i) = l.find("Using OpenCL Device ") {
        let rest = &l[i + "Using OpenCL Device ".len()..];
        let name = rest.split_once(": ").map_or(rest, |x| x.1);
        m.device = name.split(" (").next().unwrap_or(name).trim().to_string();
    }
    if l.contains("Performing autotuning") {
        m.tuned_now = true;
    }
}

fn query(id: &str, visits: i64) -> String {
    json!({"id": id, "moves": [], "rules": "japanese", "komi": 6.5, "boardXSize": 19, "boardYSize": 19, "maxVisits": visits}).to_string()
}

pub fn measure(exe: &Path, model: &str, human: Option<&str>, config: &str, home: &Path, visits: i64, timeout: Duration) -> Result<Measure, String> {
    let home_s = home.to_string_lossy().into_owned();
    let cfg = crate::engine::private_config(config, &home_s)?;
    let mut cmd = Command::new(exe);
    cmd.arg("analysis").arg("-model").arg(model);
    if let Some(h) = human.filter(|h| !h.is_empty()) {
        cmd.arg("-human-model").arg(h);
    }
    cmd.arg("-config").arg(&cfg).arg("-override-config").arg(format!("homeDataDir={home_s}"));
    cmd.current_dir(home).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    if std::env::var_os("RUSTICL_ENABLE").is_none() {
        cmd.env("RUSTICL_ENABLE", "radeonsi");
    }
    iq_common::platform::hide_console(&mut cmd);
    let t0 = Instant::now();
    let mut child = cmd.spawn().map_err(|e| {
        let _ = std::fs::remove_file(&cfg);
        format!("{} does not start: {e}", exe.display())
    })?;
    let mut stdin = child.stdin.take().unwrap();
    let (tx, rx) = std::sync::mpsc::channel::<Result<String, String>>();
    let out = child.stdout.take().unwrap();
    let txo = tx.clone();
    std::thread::spawn(move || {
        for l in BufReader::new(out).lines().map_while(Result::ok) {
            if txo.send(Ok(l)).is_err() {
                break;
            }
        }
    });
    let err = child.stderr.take().unwrap();
    std::thread::spawn(move || {
        for l in BufReader::new(err).lines().map_while(Result::ok) {
            if tx.send(Err(l)).is_err() {
                break;
            }
        }
    });
    let mut m = Measure::default();
    let mut last_err = String::new();
    let mut wait = |id: &str, until: Instant, m: &mut Measure| -> Result<i64, String> {
        loop {
            match rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
                Ok(Ok(l)) => {
                    let Ok(v) = serde_json::from_str::<Value>(&l) else { continue };
                    if v.get("id").and_then(Value::as_str) != Some(id) {
                        continue;
                    }
                    if let Some(e) = v.get("error").and_then(Value::as_str) {
                        return Err(format!("KataGo: {e}"));
                    }
                    if v.get("warning").is_some() {
                        continue;
                    }
                    return Ok(v.pointer("/rootInfo/visits").and_then(Value::as_i64).unwrap_or(0));
                }
                Ok(Err(l)) => {
                    read_stderr_line(&l, m);
                    if !l.trim().is_empty() {
                        last_err = l.trim().to_string();
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => return Err(format!("no answer within {} s", timeout.as_secs())),
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    return Err(if last_err.is_empty() { "the engine ended".into() } else { format!("the engine ended: {last_err}") });
                }
            }
        }
    };
    let res = (|| -> Result<(), String> {
        writeln!(stdin, "{}", query("warm", 8)).and_then(|_| stdin.flush()).map_err(|e| format!("the engine ended at its start ({e})"))?;
        wait("warm", t0 + timeout, &mut m)?;
        m.start_s = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        writeln!(stdin, "{}", query("timed", visits)).and_then(|_| stdin.flush()).map_err(|e| format!("the engine ended ({e})"))?;
        let n = wait("timed", t1 + timeout, &mut m)?;
        let dt = t1.elapsed().as_secs_f64().max(1e-3);
        m.vps = n.max(1) as f64 / dt;
        Ok(())
    })();
    drop(stdin);
    let end = Instant::now() + Duration::from_secs(10);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            _ if Instant::now() >= end => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
            _ => std::thread::sleep(Duration::from_millis(20)),
        }
    }
    let _ = std::fs::remove_file(&cfg);
    res.map(|_| m)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Job {
    pub gpu_exe: PathBuf,
    pub cpu_exe: PathBuf,
    pub model: String,
    pub human: Option<String>,
    pub config: String,
    pub home: PathBuf,
    pub cache: PathBuf,
    pub key: String,
}

pub fn run(job: &Job, gpu: &dyn Fn(&Job) -> Result<Measure, String>, cpu: &dyn Fn(&Job) -> Result<Measure, String>) -> ProbeResult {
    let when = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let mut r = ProbeResult { key: job.key.clone(), when, ..Default::default() };
    match gpu(job) {
        Ok(g) => {
            r.opencl_ok = g.vps > 0.0;
            r.device = g.device;
            r.start_s = g.start_s;
            r.tuned_now = g.tuned_now;
            r.gpu_vps = g.vps;
            r.cpu_vps = cpu(job).map_or(0.0, |c| c.vps);
        }
        Err(e) => r.error = e,
    }
    save(&job.cache, &r);
    r
}

pub fn run_real(job: &Job) -> ProbeResult {
    run(
        job,
        &|j| measure(&j.gpu_exe, &j.model, j.human.as_deref(), &j.config, &j.home, GPU_PROBE_VISITS, Duration::from_secs(GPU_PROBE_SECONDS)),
        &|j| measure(&j.cpu_exe, &j.model, j.human.as_deref(), &j.config, &j.home, CPU_PROBE_VISITS, Duration::from_secs(CPU_PROBE_SECONDS)),
    )
}

struct Probe {
    running: bool,
    started: bool,
    done: Option<(ProbeResult, Instant)>,
}

static PROBE: Mutex<Probe> = Mutex::new(Probe { running: false, started: false, done: None });

pub fn start_background(job: Job) -> bool {
    {
        let mut p = PROBE.lock().unwrap();
        if p.started {
            return false;
        }
        p.started = true;
        p.running = true;
    }
    std::thread::Builder::new()
        .name("katago-gpu-probe".into())
        .spawn(move || {
            let r = run_real(&job);
            let mut p = PROBE.lock().unwrap();
            p.running = false;
            p.done = Some((r, Instant::now()));
        })
        .is_ok()
}

pub fn probe_running() -> bool {
    PROBE.lock().unwrap().running
}

pub fn peek_done() -> Option<(ProbeResult, Instant)> {
    PROBE.lock().unwrap().done.clone()
}

pub fn take_done() -> Option<ProbeResult> {
    PROBE.lock().unwrap().done.take().map(|d| d.0)
}

pub fn mark_failed(gpu_exe: &Path, error: &str) {
    if let Some(key) = cache_key(gpu_exe, &opencl_dll()) {
        let mut r = cached(&cache_path(), &key).unwrap_or(ProbeResult { key, ..Default::default() });
        r.opencl_ok = false;
        r.error = format!("the engine stopped: {error}");
        save(&cache_path(), &r);
    }
}

pub fn doctor_text() -> String {
    let cfg = go::config::Config::load(&go::config::config_path());
    let engine = cfg.data.get("engine").and_then(|v| v.as_object()).cloned();
    let mut out = String::new();
    match crate::engine::discover_with(false, engine.as_ref()) {
        Ok(p) => {
            out.push_str(&format!("  Go's KataGo: {} ({})\n", p.exe, if p.opencl { "OpenCL build" } else { "CPU build" }));
            if !p.why.is_empty() {
                out.push_str(&format!("    because: {}\n", p.why));
            }
        }
        Err(e) => out.push_str(&format!("  Go's KataGo: none ({e})\n")),
    }
    out.push_str(&format!("  Go's KataGo data (tuning, logs): {}; remembered test: {}\n", katago_home().display(), cache_path().display()));
    out
}

#[cfg(windows)]
impl crate::App {
    pub(crate) fn gpu_after_start(&mut self, paths: &crate::engine::EnginePaths, custom: bool) -> bool {
        let Some(g) = paths.probe_gpu.as_ref().filter(|_| !custom) else { return false };
        let Some(key) = cache_key(Path::new(g), &opencl_dll()) else { return false };
        let job = Job {
            gpu_exe: g.into(),
            cpu_exe: paths.exe.clone().into(),
            model: paths.model.clone(),
            human: paths.human_model.clone(),
            config: paths.config.clone(),
            home: PathBuf::from(crate::engine::data_dir()),
            cache: cache_path(),
            key,
        };
        if start_background(job) || probe_running() {
            self.say(TUNING_MSG, false);
            return true;
        }
        false
    }

    pub(crate) fn gpu_step(&mut self) -> bool {
        let Some((r, since)) = peek_done() else {
            if probe_running() && (self.status.is_empty() || self.status.starts_with("KataGo engine")) {
                self.say(TUNING_MSG, false);
                return true;
            }
            return self.gpu_tuning_note();
        };
        let tuning_shown = self.status == TUNING_MSG;
        if !r.gpu_better() {
            take_done();
            if tuning_shown {
                let why = if r.opencl_ok { "the graphics card is not faster here" } else { "the graphics card does not work for it (sgw.exe doctor says why)" };
                self.say(format!("Go stays on the processor: {why}."), false);
                return true;
            }
            return false;
        }
        let on_gpu = self.analyzer.as_ref().is_some_and(|a| a.paths.opencl);
        if on_gpu || self.analyzer.is_none() || !self.engine_allowed {
            take_done();
            if tuning_shown {
                self.say(format!("The graphics card is ready: Go uses it from its next start ({}).", r.summary()), false);
                return true;
            }
            return false;
        }
        if self.ai_job.is_some() || (self.analyzer.as_ref().is_some_and(|a| a.busy()) && since.elapsed() < Duration::from_secs(20)) {
            return false;
        }
        take_done();
        self.restart_engine();
        if self.analyzer.as_ref().is_some_and(|a| a.paths.opencl) {
            self.say(format!("Go now uses the graphics card ({}).", r.summary()), false);
        }
        true
    }

    fn gpu_tuning_note(&mut self) -> bool {
        let Some(a) = self.analyzer.as_ref().filter(|a| a.paths.opencl) else { return false };
        if !(self.status.starts_with("KataGo engine starting") || self.status.starts_with("KataGo engine restarting")) {
            return false;
        }
        if a.engine.stderr_tail().iter().any(|l| l.contains("Performing autotuning")) {
            self.say(TUNING_WAIT_MSG, false);
            return true;
        }
        false
    }

    pub(crate) fn gpu_fallback(&mut self) -> bool {
        let Some(a) = self.analyzer.as_ref().filter(|a| a.paths.gpu_auto && !a.engine.check_alive()) else { return false };
        let tail = a.engine.stderr_tail();
        let last = (tail.iter().rev().find(|l| l.contains("xception") || l.contains("rror")))
            .or_else(|| tail.iter().rev().find(|l| !l.trim().is_empty()))
            .cloned()
            .unwrap_or_else(|| "no message".into());
        mark_failed(Path::new(&a.paths.exe), &last);
        self.restart_engine();
        self.say("The graphics card stopped working for Go: the processor plays from now on.", false);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(gpu: f64, cpu: f64) -> ProbeResult {
        ProbeResult { key: "k".into(), opencl_ok: true, device: "Card".into(), gpu_vps: gpu, cpu_vps: cpu, ..Default::default() }
    }

    fn here() -> Facts {
        Facts { want: Some((Want::Auto, "")), gpu_exe: true, cpu_exe: true, opencl_dll: true, cached: None, tuned: false, cpu_kind: "AVX2" }
    }

    #[test]
    fn overrides_env_first_then_setting() {
        assert_eq!(want_from(Some("cpu"), Some("opencl")), (Want::Cpu, "GO_KATAGO_BUILD"));
        assert_eq!(want_from(Some("opencl"), None), (Want::OpenCl, "GO_KATAGO_BUILD"));
        assert_eq!(want_from(Some("auto"), Some("cpu")), (Want::Cpu, "Settings -> Engine files"));
        assert_eq!(want_from(Some("nonsense"), Some("gpu")), (Want::OpenCl, "Settings -> Engine files"));
        assert_eq!(want_from(None, Some("auto")).0, Want::Auto);
        assert_eq!(want_from(None, None).0, Want::Auto);
    }

    #[test]
    fn override_env_wins_over_everything() {
        let mut f = here();
        f.cached = Some(ok(200.0, 20.0));
        f.tuned = true;
        f.want = Some((Want::Cpu, "GO_KATAGO_BUILD"));
        assert_eq!(decide(&f).build, Build::Cpu);
        let mut f = here();
        f.opencl_dll = false;
        f.want = Some((Want::OpenCl, "GO_KATAGO_BUILD"));
        assert_eq!(decide(&f).build, Build::OpenCl, "forced even without OpenCL.dll");
        f.gpu_exe = false;
        assert_eq!(decide(&f).build, Build::Cpu, "no OpenCL build to force");
    }

    #[test]
    fn no_opencl_dll_means_cpu_without_probe() {
        let mut f = here();
        f.opencl_dll = false;
        let d = decide(&f);
        assert_eq!(d.build, Build::Cpu);
        assert!(d.why.contains("OpenCL.dll"), "{}", d.why);
    }

    #[test]
    fn no_opencl_build_means_cpu() {
        let mut f = here();
        f.gpu_exe = false;
        assert_eq!(decide(&f).build, Build::Cpu);
    }

    #[test]
    fn untested_card_probes_while_the_cpu_plays() {
        let d = decide(&here());
        assert_eq!(d.build, Build::CpuWhileProbing);
        let mut f = here();
        f.cpu_kind = "SSE2, no AVX2";
        assert!(decide(&f).why.contains("no AVX2"));
    }

    #[test]
    fn tested_card_is_used_when_clearly_faster_and_tuned() {
        let mut f = here();
        f.cached = Some(ok(196.0, 22.7));
        f.tuned = true;
        assert_eq!(decide(&f).build, Build::OpenCl);
        f.tuned = false;
        assert_eq!(decide(&f).build, Build::CpuWhileProbing, "tuning file gone: tuned again in the background");
        f.tuned = true;
        f.cached = Some(ok(24.0, 22.7));
        assert_eq!(decide(&f).build, Build::Cpu, "not clearly faster");
        f.cached = Some(ok(50.0, 0.0));
        assert_eq!(decide(&f).build, Build::OpenCl, "processor not timed: the working card");
    }

    #[test]
    fn failed_probe_means_cpu_and_says_why() {
        let mut f = here();
        f.cached = Some(ProbeResult { key: "k".into(), opencl_ok: false, error: "no answer within 300 s".into(), ..Default::default() });
        f.tuned = true;
        let d = decide(&f);
        assert_eq!(d.build, Build::Cpu);
        assert!(d.why.contains("no answer within 300 s"), "{}", d.why);
    }

    #[test]
    fn missing_cpu_build_uses_the_card() {
        let mut f = here();
        f.cpu_exe = false;
        assert_eq!(decide(&f).build, Build::OpenCl);
    }

    fn job(dir: &Path) -> Job {
        Job {
            gpu_exe: dir.join("katago.exe"),
            cpu_exe: dir.join("cpu.exe"),
            model: "m".into(),
            human: None,
            config: "c".into(),
            home: dir.to_path_buf(),
            cache: dir.join("katago_gpu.json"),
            key: "K|1|2|3|4".into(),
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("go_ui_gpu_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn probe_outcomes_are_remembered() {
        let d = scratch("remember");
        let j = job(&d);
        let m = |vps: f64| Measure { start_s: 30.0, vps, device: "Card".into(), tuned_now: true };
        let r = run(&j, &|_| Err("the engine ended: no OpenCL device".into()), &|_| panic!("the CPU is not timed after a failed card"));
        assert!(!r.opencl_ok);
        let back = cached(&j.cache, &j.key).unwrap();
        assert_eq!(back.error, "the engine ended: no OpenCL device");
        assert!(!back.gpu_better());
        let r = run(&j, &|_| Ok(m(196.0)), &|_| Ok(m(22.7)));
        assert!(r.gpu_better());
        let back = cached(&j.cache, &j.key).unwrap();
        assert!(back.gpu_better() && back.device == "Card" && back.tuned_now);
        let r = run(&j, &|_| Ok(m(40.0)), &|_| Err("x".into()));
        assert!(r.gpu_better() && r.cpu_vps == 0.0);
        let mut other = r.clone();
        other.key = "other".into();
        save(&j.cache, &other);
        assert!(cached(&j.cache, &j.key).is_some() && cached(&j.cache, "other").is_some());
        forget(&j.cache);
        assert!(cached(&j.cache, &j.key).is_none());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn stderr_names_the_device_and_the_tuning() {
        let mut m = Measure::default();
        read_stderr_line("2026-12-16 17:40:04-0800: Using OpenCL Device 0: Radeon 8060S Graphics (radeonsi, strix_halo, ACO) (AMD) (score 11000300)", &mut m);
        read_stderr_line("Performing autotuning", &mut m);
        assert_eq!(m.device, "Radeon 8060S Graphics");
        assert!(m.tuned_now);
    }

    #[test]
    fn tuning_file_is_seen() {
        let d = scratch("tuned");
        assert!(!tuned_in(&d));
        std::fs::create_dir_all(d.join("opencltuning")).unwrap();
        std::fs::write(d.join("opencltuning/tune11_gpuCard_x19_y19_c384_mv14.txt"), "x").unwrap();
        assert!(tuned_in(&d));
        let _ = std::fs::remove_dir_all(&d);
    }
}
