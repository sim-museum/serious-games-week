// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use serde_json::Value;
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const PROBE_SECONDS: u64 = 240;

#[derive(Clone, Debug)]
pub struct Paths {
    pub engine: PathBuf,
    pub nets: PathBuf,
    pub cpu: PathBuf,
    pub cuda: PathBuf,
    pub opencl: PathBuf,
}

impl Paths {
    pub fn new(root: &Path) -> Paths {
        let engine = root.join("engine");
        Paths {
            nets: engine.join("nets"),
            cpu: engine.join(iq_common::platform::exe_name("lc0-kramnik")),
            cuda: engine.join(iq_common::platform::exe_name("lc0-kramnik-gpu")),
            opencl: engine.join(iq_common::platform::exe_name("lc0-kramnik-opencl")),
            engine,
        }
    }
}

pub fn cache_path() -> PathBuf {
    let base = match std::env::var("XDG_CACHE_HOME") {
        Ok(v) if !v.is_empty() => PathBuf::from(v),
        _ => PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".cache"),
    };
    base.join("kramnikChess").join("lc0_backends.json")
}

fn is_exec(p: &Path) -> bool {
    iq_common::platform::is_executable(p)
}

pub fn gpu_vendors() -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Ok(rd) = std::fs::read_dir("/sys/class/drm") else { return out };
    for e in rd.flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        if n.strip_prefix("card").and_then(|r| r.chars().next()).is_some_and(|c| c.is_ascii_digit()) {
            if let Ok(v) = std::fs::read_to_string(e.path().join("device/vendor")) {
                let v = v.trim().to_lowercase();
                out.insert(
                    match v.as_str() {
                        "0x10de" => "nvidia",
                        "0x1002" => "amd",
                        "0x8086" => "intel",
                        other => other,
                    }
                    .to_string(),
                );
            }
        }
    }
    out
}

pub fn work_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        let d = cache_path().parent()?.join("lc0");
        std::fs::create_dir_all(&d).ok()?;
        Some(d)
    } else {
        None
    }
}

pub fn run_env(backend: &str) -> Vec<(String, String)> {
    let mut env = Vec::new();
    if backend == "opencl" && gpu_vendors().contains("amd") && std::env::var_os("RUSTICL_ENABLE").is_none() {
        env.push(("RUSTICL_ENABLE".to_string(), "radeonsi".to_string()));
    }
    env
}

pub fn leela_args(net: &str, backend: &str) -> Vec<String> {
    vec![format!("--weights={net}"), format!("--backend={backend}"), "--threads=2".to_string()]
}

fn opencl_loader_present() -> bool {
    #[cfg(windows)]
    {
        let sys = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        sys.join("System32").join("OpenCL.dll").is_file()
    }
    #[cfg(not(windows))]
    {
        Path::new("/etc/OpenCL/vendors").exists() || std::env::var("OCL_ICD_VENDORS").is_ok_and(|v| !v.is_empty())
    }
}

pub fn candidates(p: &Paths) -> Vec<(PathBuf, &'static str)> {
    let mut out = Vec::new();
    if gpu_vendors().contains("nvidia") {
        out.push((p.cuda.clone(), "cuda-fp16"));
    }
    if opencl_loader_present() {
        out.push((p.opencl.clone(), "opencl"));
    }
    out.into_iter().filter(|(b, _)| is_exec(b)).collect()
}

pub fn probe_net(p: &Paths) -> Option<PathBuf> {
    let mut nets: Vec<(u64, PathBuf)> = std::fs::read_dir(&p.nets)
        .ok()?
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.starts_with("kramnik-") && n.ends_with(".pb.gz")
        })
        .filter_map(|e| Some((e.metadata().ok()?.len(), e.path())))
        .collect();
    nets.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    nets.into_iter().next().map(|x| x.1)
}

pub fn search_once(binary: &Path, backend: &str, net: &Path, timeout: u64) -> bool {
    let mut cmd = Command::new(binary);
    cmd.arg(format!("--weights={}", net.display()))
        .arg(format!("--backend={backend}"))
        .arg("--threads=1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(iq_common::logs::engine_stderr());
    iq_common::platform::hide_console(&mut cmd);
    if let Some(d) = work_dir() {
        cmd.current_dir(d);
    }
    for (k, v) in run_env(backend) {
        cmd.env(k, v);
    }
    let Ok(mut child) = cmd.spawn() else { return false };
    let mut stdin = child.stdin.take().unwrap();
    let out = child.stdout.take().unwrap();
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || {
        for l in BufReader::new(out).lines().map_while(Result::ok) {
            if tx.send(l).is_err() {
                break;
            }
        }
    });
    let mut ok = false;
    if stdin.write_all(b"uci\nisready\nposition startpos\ngo nodes 1\n").and_then(|_| stdin.flush()).is_ok() {
        let end = Instant::now() + Duration::from_secs(timeout);
        loop {
            let left = end.saturating_duration_since(Instant::now());
            match rx.recv_timeout(left) {
                Ok(l) if l.starts_with("bestmove") => {
                    ok = !matches!(l.split_whitespace().nth(1), Some("(none)") | Some("0000"));
                    break;
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
        let _ = stdin.write_all(b"quit\n");
        let _ = stdin.flush();
    }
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
            _ => std::thread::sleep(Duration::from_millis(5)),
        }
    }
    ok
}

pub fn cache_key(binary: &Path, backend: &str) -> Option<String> {
    let real = std::fs::canonicalize(binary).unwrap_or_else(|_| binary.to_path_buf());
    let md = std::fs::metadata(&real).ok()?;
    #[cfg(unix)]
    let mtime = {
        use std::os::unix::fs::MetadataExt;
        md.mtime()
    };
    #[cfg(not(unix))]
    let mtime = md.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64);
    Some(format!("{}|{}|{}|{}", real.display(), backend, md.len(), mtime))
}

pub fn load_cache(path: &Path) -> Vec<(String, Value)> {
    let Ok(text) = std::fs::read_to_string(path) else { return vec![] };
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(m)) => m.into_iter().collect(),
        _ => vec![],
    }
}

fn py_json_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            '\u{8}' => o.push_str("\\b"),
            '\u{c}' => o.push_str("\\f"),
            c if (c as u32) < 0x20 || (c as u32) > 0x7e => {
                let mut b = [0u16; 2];
                for u in c.encode_utf16(&mut b) {
                    o.push_str(&format!("\\u{:04x}", u));
                }
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

pub fn cache_json(cache: &[(String, Value)]) -> String {
    if cache.is_empty() {
        return "{}".into();
    }
    let body: Vec<String> = cache
        .iter()
        .map(|(k, v)| {
            let val = match v {
                Value::Bool(b) => b.to_string(),
                Value::Null => "null".into(),
                other => other.to_string(),
            };
            format!(" {}: {}", py_json_str(k), val)
        })
        .collect();
    format!("{{\n{}\n}}", body.join(",\n"))
}

pub fn save_cache(path: &Path, cache: &[(String, Value)]) {
    let _ = (|| -> std::io::Result<()> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        let mut tmp = path.as_os_str().to_owned();
        tmp.push(".tmp");
        std::fs::write(&tmp, cache_json(cache))?;
        std::fs::rename(&tmp, path)
    })();
}

pub fn works_with(p: &Paths, cache_file: &Path, binary: &Path, backend: &str, fresh: bool,
                  probe: &dyn Fn(&Path, &str, &Path) -> bool) -> bool {
    let (Some(key), Some(net)) = (cache_key(binary, backend), probe_net(p)) else { return false };
    let mut cache = load_cache(cache_file);
    if !fresh {
        if let Some((_, v)) = cache.iter().find(|(k, _)| *k == key) {
            return match v {
                Value::Bool(b) => *b,
                Value::Null => false,
                Value::Number(n) => n.as_f64().unwrap_or(0.0) != 0.0,
                Value::String(s) => !s.is_empty(),
                Value::Array(a) => !a.is_empty(),
                Value::Object(o) => !o.is_empty(),
            };
        }
    }
    let ok = probe(binary, backend, &net);
    match cache.iter_mut().find(|(k, _)| *k == key) {
        Some(e) => e.1 = Value::Bool(ok),
        None => cache.push((key, Value::Bool(ok))),
    }
    save_cache(cache_file, &cache);
    ok
}

pub fn works(p: &Paths, binary: &Path, backend: &str, fresh: bool) -> bool {
    works_with(p, &cache_path(), binary, backend, fresh, &|b, k, n| search_once(b, k, n, PROBE_SECONDS))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub binary: PathBuf,
    pub backend: String,
    pub on_gpu: bool,
}

static CHOICE: Mutex<Option<Choice>> = Mutex::new(None);

pub fn choose(p: &Paths) -> Choice {
    let mut g = CHOICE.lock().unwrap();
    if g.is_none() {
        *g = Some(match std::env::var("KRAMNIK_LC0") {
            Ok(b) if !b.is_empty() => {
                let be = match std::env::var("KRAMNIK_LC0_BACKEND") {
                    Ok(v) => v,
                    Err(_) => "blas".to_string(),
                };
                Choice { binary: PathBuf::from(b), on_gpu: be != "blas", backend: be }
            }
            _ => candidates(p)
                .into_iter()
                .find(|(b, k)| works(p, b, k, false))
                .map(|(b, k)| Choice { binary: b, backend: k.to_string(), on_gpu: true })
                .unwrap_or(Choice { binary: p.cpu.clone(), backend: "blas".into(), on_gpu: false }),
        });
    }
    g.clone().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_format_matches_json_dump_indent_1() {
        assert_eq!(cache_json(&[]), "{}");
        let c = vec![("/a/b|opencl|10|5".to_string(), Value::Bool(true)), ("é\"x".to_string(), Value::Bool(false))];
        assert_eq!(cache_json(&c), "{\n \"/a/b|opencl|10|5\": true,\n \"\\u00e9\\\"x\": false\n}");
    }
}
