// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::pyjson::py_json_dumps;

pub const PONDER_KEY: &str = "_kt_continuous";

#[derive(Debug, Clone)]
pub struct EngineConfig {
    pub max_visits: i64,
    pub fast_visits: Option<i64>,
    pub max_time: f64,
    pub wide_root_noise: f64,
    pub enable_ownership: bool,
    pub base_priority: i64,
}

impl Default for EngineConfig {
    fn default() -> Self {
        EngineConfig {
            max_visits: 500,
            fast_visits: Some(25),
            max_time: 8.0,
            wide_root_noise: 0.04,
            enable_ownership: true,
            base_priority: 0,
        }
    }
}

fn py_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}
use serde_json::{json, Map, Value};
use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub const PONDERING_REPORT_DT: f64 = 0.25;
pub const PONDER_MAX_VISITS: i64 = 10_000_000;
pub const DATA_FOLDER: &str = "~/.katrain";
const STDERR_TAIL: usize = 200;

pub fn default_data_dir() -> String {
    match std::env::var("HOME") {
        Ok(h) if !h.is_empty() => format!("{}/.katrain", h.trim_end_matches('/')),
        _ => DATA_FOLDER.to_string(),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct KataGoCommand {
    pub argv: Vec<String>,
    pub shell: bool,
}

impl KataGoCommand {
    pub fn local(exe: &str, model: &str, config: &str, human_model: Option<&str>, home_data_dir: &str) -> KataGoCommand {
        let mut argv: Vec<String> = vec![exe.into(), "analysis".into(), "-model".into(), model.into()];
        if let Some(h) = human_model.filter(|h| !h.is_empty()) {
            argv.push("-human-model".into());
            argv.push(h.into());
        }
        argv.extend(["-config".to_string(), config.to_string(), "-override-config".to_string(), format!("homeDataDir={home_data_dir}")]);
        KataGoCommand { argv, shell: false }
    }

    pub fn custom(command: &str) -> KataGoCommand {
        KataGoCommand { argv: vec![command.to_string()], shell: true }
    }
}

pub fn resolve_engine_path(exe: &str) -> Result<String, String> {
    let p = std::path::Path::new(exe);
    let has_dir = p.parent().is_some_and(|d| !d.as_os_str().is_empty());
    if has_dir {
        return if p.is_file() { Ok(exe.to_string()) } else { Err(format!("Kata exe not found: {exe}")) };
    }
    let path = std::env::var("PATH").unwrap_or_else(|_| ".".into());
    let mut dirs: Vec<String> = path.split(':').map(|s| s.to_string()).collect();
    dirs.push("/opt/homebrew/bin/".into());
    for d in dirs {
        let c = std::path::Path::new(&d).join(exe);
        if c.is_file() {
            return Ok(c.to_string_lossy().to_string());
        }
    }
    Err(format!("Kata exe not found in path: {exe}"))
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pending {
    pub node: Option<usize>,
    pub refine_move: Option<(Option<(i32, i32)>, Option<bool>)>,
    pub find_alternatives: bool,
    pub region_of_interest: bool,
}

#[derive(Debug, Clone)]
pub enum Event {
    Analysis { id: String, pending: Pending, analysis: Value, partial: bool },
    QueryError { id: String, pending: Pending, error: Value },
    EngineError { message: String, code: Option<String> },
    Log(String),
}

struct WriteItem {
    query: Map<String, Value>,
    pending: Option<Pending>,
    generation: u64,
}

struct Proc {
    child: Mutex<Child>,
    pid: u32,
}

struct State {
    queries: HashMap<String, (Pending, Instant)>,
    ponder_query: Option<Map<String, Value>>,
    query_counter: u64,
    base_priority: i64,
    query_generation: u64,
    process: Option<Arc<Proc>>,
    write_tx: Option<Sender<WriteItem>>,
    run_id: u64,
    stderr_tail: VecDeque<String>,
    last_exit: Option<i32>,
    threads: Vec<JoinHandle<()>>,
}

struct Shared {
    st: Mutex<State>,
    events: Sender<Event>,
    queued: AtomicUsize,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.st.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn emit(&self, e: Event) {
        let _ = self.events.send(e);
    }
}

pub struct KataGoEngine {
    shared: Arc<Shared>,
    events_rx: Mutex<Receiver<Event>>,
    command: KataGoCommand,
    pub config: EngineConfig,
}

#[cfg(unix)]
fn terminate_process(proc_: &Proc) {
    unsafe extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }
    unsafe {
        kill(proc_.pid as i32, 15);
    }
}
#[cfg(not(unix))]
fn terminate_process(proc_: &Proc) {
    let _ = proc_.child.lock().unwrap().kill();
}

fn poll(p: &Proc) -> Option<i32> {
    let mut c = p.child.lock().unwrap_or_else(|e| e.into_inner());
    match c.try_wait() {
        Ok(Some(status)) => Some(exit_code(&status)),
        Ok(None) => None,
        Err(_) => Some(-1),
    }
}

#[cfg(unix)]
fn exit_code(s: &std::process::ExitStatus) -> i32 {
    use std::os::unix::process::ExitStatusExt;
    s.code().unwrap_or_else(|| -s.signal().unwrap_or(1))
}
#[cfg(not(unix))]
fn exit_code(s: &std::process::ExitStatus) -> i32 {
    s.code().unwrap_or(-1)
}

fn py_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| py_eq(p, q)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| py_eq(v, w))),
        _ => a == b,
    }
}

impl KataGoEngine {
    pub fn new(command: KataGoCommand, config: EngineConfig) -> Result<KataGoEngine, String> {
        let (tx, rx) = channel();
        let shared = Arc::new(Shared {
            st: Mutex::new(State {
                queries: HashMap::new(),
                ponder_query: None,
                query_counter: 0,
                base_priority: config.base_priority,
                query_generation: 0,
                process: None,
                write_tx: None,
                run_id: 0,
                stderr_tail: VecDeque::new(),
                last_exit: None,
                threads: vec![],
            }),
            events: tx,
            queued: AtomicUsize::new(0),
        });
        let e = KataGoEngine { shared, events_rx: Mutex::new(rx), command, config };
        e.start()?;
        Ok(e)
    }

    pub fn start(&self) -> Result<(), String> {
        let mut st = self.shared.lock();
        let mut cmd = if self.command.shell {
            #[cfg(not(windows))]
            let c = {
                let mut c = Command::new("sh");
                c.arg("-c").arg(&self.command.argv[0]);
                c
            };
            #[cfg(windows)]
            let c = {
                use std::os::windows::process::CommandExt;
                let mut c = Command::new("cmd");
                c.arg("/C").raw_arg(&self.command.argv[0]);
                c
            };
            c
        } else {
            let mut c = Command::new(&self.command.argv[0]);
            c.args(&self.command.argv[1..]);
            c
        };
        iq_common::platform::hide_console(&mut cmd);
        cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                let msg = format!("Starting Kata failed: {:?}: {e}", self.command.argv);
                self.shared.emit(Event::EngineError { message: msg.clone(), code: Some("c".into()) });
                return Err(msg);
            }
        };
        let stdin = child.stdin.take().unwrap();
        let stdout = child.stdout.take().unwrap();
        let stderr = child.stderr.take().unwrap();
        let proc_ = Arc::new(Proc { pid: child.id(), child: Mutex::new(child) });
        st.run_id += 1;
        let run = st.run_id;
        let (wtx, wrx) = channel::<WriteItem>();
        st.write_tx = Some(wtx);
        st.process = Some(proc_.clone());
        self.shared.queued.store(0, Ordering::SeqCst);
        let (s1, p1) = (self.shared.clone(), proc_.clone());
        let (s2, p2) = (self.shared.clone(), proc_.clone());
        let (s3, p3) = (self.shared.clone(), proc_.clone());
        st.threads = vec![
            std::thread::spawn(move || read_thread(s1, p1, run, stdout)),
            std::thread::spawn(move || stderr_thread(s2, p2, run, stderr)),
            std::thread::spawn(move || write_thread(s3, p3, run, stdin, wrx)),
        ];
        Ok(())
    }

    pub fn poll_events(&self) -> Vec<Event> {
        let rx = self.events_rx.lock().unwrap();
        rx.try_iter().collect()
    }

    pub fn recv_event(&self, timeout: Duration) -> Option<Event> {
        self.events_rx.lock().unwrap().recv_timeout(timeout).ok()
    }

    pub fn stderr_tail(&self) -> Vec<String> {
        self.shared.lock().stderr_tail.iter().cloned().collect()
    }

    pub fn send_query(&self, query: Value, pending: Option<Pending>) {
        let Value::Object(query) = query else { return };
        let st = self.shared.lock();
        let item = WriteItem { query, pending, generation: st.query_generation };
        if let Some(tx) = &st.write_tx {
            self.shared.queued.fetch_add(1, Ordering::SeqCst);
            if tx.send(item).is_err() {
                self.shared.queued.fetch_sub(1, Ordering::SeqCst);
            }
        }
    }

    pub fn on_new_game(&self) {
        let mut st = self.shared.lock();
        st.base_priority += 1;
        st.query_generation += 1;
        self.terminate_queries_locked(&mut st, None);
        st.ponder_query = None;
        st.queries.clear();
    }

    pub fn terminate_queries(&self, only_for_node: Option<usize>) {
        let mut st = self.shared.lock();
        self.terminate_queries_locked(&mut st, only_for_node);
    }

    fn terminate_queries_locked(&self, st: &mut State, only_for_node: Option<usize>) {
        let mut ids: Vec<(String, Option<usize>)> = st.queries.iter().map(|(k, (p, _))| (k.clone(), p.node)).collect();
        ids.sort_by_key(|(k, _)| query_number(k));
        for (id, node) in ids {
            if only_for_node.is_none() || only_for_node == node {
                terminate_query_locked(&self.shared, st, &id, true);
            }
        }
    }

    pub fn stop_pondering(&self) {
        let mut st = self.shared.lock();
        stop_pondering_locked(&self.shared, &mut st);
    }

    pub fn terminate_query(&self, query_id: &str, ignore_further_results: bool) {
        let mut st = self.shared.lock();
        terminate_query_locked(&self.shared, &mut st, query_id, ignore_further_results);
    }

    pub fn restart(&self) -> Result<(), String> {
        {
            let mut st = self.shared.lock();
            st.query_generation += 1;
            st.queries.clear();
        }
        self.shutdown();
        self.start()
    }

    pub fn pid(&self) -> Option<u32> {
        self.shared.lock().process.as_ref().map(|p| p.pid)
    }

    pub fn exit_code(&self) -> Option<i32> {
        let mut st = self.shared.lock();
        if let Some(c) = st.process.as_ref().and_then(|p| poll(p)) {
            st.last_exit = Some(c);
        }
        st.last_exit
    }

    pub fn check_alive(&self) -> bool {
        let p = self.shared.lock().process.clone();
        p.is_some_and(|p| poll(&p).is_none())
    }

    pub fn wait_to_finish(&self, timeout: Duration) -> bool {
        let t0 = Instant::now();
        loop {
            let (p, empty) = {
                let st = self.shared.lock();
                (st.process.clone(), st.queries.is_empty())
            };
            if empty {
                return true;
            }
            if p.is_none_or(|p| poll(&p).is_some()) {
                return true;
            }
            if t0.elapsed() > timeout {
                return false;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    pub fn shutdown(&self) {
        let (p, threads) = {
            let mut st = self.shared.lock();
            let p = st.process.take();
            st.write_tx = None;
            (p, std::mem::take(&mut st.threads))
        };
        if let Some(p) = &p {
            terminate_process(p);
        }
        for t in threads {
            let _ = t.join();
        }
        if let Some(p) = p {
            let _ = p.child.lock().unwrap_or_else(|e| e.into_inner()).wait();
        }
    }

    pub fn is_idle(&self) -> bool {
        let st = self.shared.lock();
        st.queries.is_empty() && self.shared.queued.load(Ordering::SeqCst) == 0
    }

    pub fn write_queue_empty(&self) -> bool {
        self.shared.queued.load(Ordering::SeqCst) == 0
    }

    pub fn queries_remaining(&self) -> usize {
        let st = self.shared.lock();
        st.queries.len() + usize::from(self.shared.queued.load(Ordering::SeqCst) != 0)
    }

    pub fn base_priority(&self) -> i64 {
        self.shared.lock().base_priority
    }
    pub fn query_counter(&self) -> u64 {
        self.shared.lock().query_counter
    }
    pub fn query_generation(&self) -> u64 {
        self.shared.lock().query_generation
    }
    pub fn has_ponder_query(&self) -> bool {
        self.shared.lock().ponder_query.is_some()
    }
    pub fn outstanding_queries(&self) -> usize {
        self.shared.lock().queries.len()
    }
}

impl Drop for KataGoEngine {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn query_number(id: &str) -> u64 {
    id.rsplit(':').next().and_then(|n| n.parse().ok()).unwrap_or(0)
}

fn send_locked(shared: &Shared, st: &State, query: Map<String, Value>) {
    let item = WriteItem { query, pending: None, generation: st.query_generation };
    if let Some(tx) = &st.write_tx {
        shared.queued.fetch_add(1, Ordering::SeqCst);
        if tx.send(item).is_err() {
            shared.queued.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

fn terminate_query_locked(shared: &Shared, st: &mut State, query_id: &str, ignore_further_results: bool) {
    let mut q = Map::new();
    q.insert("action".into(), json!("terminate"));
    q.insert("terminateId".into(), json!(query_id));
    send_locked(shared, st, q);
    if ignore_further_results {
        st.queries.remove(query_id);
    }
}

fn stop_pondering_locked(shared: &Shared, st: &mut State) {
    if let Some(pq) = st.ponder_query.take() {
        if let Some(id) = pq.get("id").and_then(|i| i.as_str()) {
            terminate_query_locked(shared, st, id, false);
        }
    }
}

fn is_current(shared: &Shared, run: u64) -> bool {
    let st = shared.lock();
    st.run_id == run && st.process.is_some()
}

fn check_dead(shared: &Shared, p: &Arc<Proc>, run: u64) -> bool {
    match poll(p) {
        None => true,
        Some(code) => {
            let mut st = shared.lock();
            if st.run_id == run && st.process.as_ref().is_some_and(|c| Arc::ptr_eq(c, p)) {
                if code != 1 {
                    shared.emit(Event::EngineError { message: format!("Engine died unexpectedly:  status {code}"), code: Some(code.to_string()) });
                }
                st.last_exit = Some(code);
                st.process = None;
            }
            false
        }
    }
}

fn contains(line: &[u8], needle: &[u8]) -> bool {
    line.windows(needle.len()).any(|w| w == needle)
}

fn read_thread(shared: Arc<Shared>, p: Arc<Proc>, run: u64, stdout: std::process::ChildStdout) {
    let mut rd = BufReader::new(stdout);
    loop {
        if !is_current(&shared, run) {
            return;
        }
        let mut raw = vec![];
        let n = rd.read_until(b'\n', &mut raw).unwrap_or(0);
        let line: &[u8] = raw.trim_ascii();
        if line.is_empty() {
            if n == 0 {
                std::thread::sleep(Duration::from_millis(20));
            }
            if !check_dead(&shared, &p, run) {
                return;
            }
            continue;
        }
        if contains(line, b"Uncaught exception") {
            shared.emit(Event::EngineError { message: format!("KataGo Engine Failed: {}", String::from_utf8_lossy(line)), code: Some("KATAGO-EXCEPTION".into()) });
            return;
        }
        let analysis: Value = match serde_json::from_slice(line) {
            Ok(a) => a,
            Err(e) => {
                shared.emit(Event::Log(format!("Unexpected exception {e} while processing KataGo output {}", String::from_utf8_lossy(line))));
                continue;
            }
        };
        let Some(query_id) = analysis.get("id").and_then(|i| i.as_str()).map(|s| s.to_string()) else {
            shared.emit(Event::Log(format!("Error without ID {} received from KataGo", py_json_dumps(&analysis))));
            continue;
        };
        let query = shared.lock().queries.get(&query_id).map(|(p, _)| p.clone());
        let Some(pending) = query else {
            continue;
        };
        if analysis.get("error").is_some() {
            shared.lock().queries.remove(&query_id);
            shared.emit(Event::QueryError { id: query_id, pending, error: analysis });
        } else if analysis.get("warning").is_some() || analysis.get("terminateId").is_some() {
        } else {
            let partial = analysis.get("isDuringSearch").and_then(|v| v.as_bool()).unwrap_or(false);
            if !partial {
                shared.lock().queries.remove(&query_id);
            }
            let results_exist = !analysis.get("noResults").and_then(|v| v.as_bool()).unwrap_or(false);
            if results_exist {
                if analysis.get("rootInfo").is_some_and(|r| r.get("visits").is_some()) {
                    shared.emit(Event::Analysis { id: query_id, pending, analysis, partial });
                } else {
                    shared.emit(Event::Log(format!("Unexpected exception 'visits' while processing KataGo output {}", py_json_dumps(&analysis))));
                }
            }
        }
    }
}

fn stderr_thread(shared: Arc<Shared>, p: Arc<Proc>, run: u64, stderr: std::process::ChildStderr) {
    let mut rd = BufReader::new(stderr);
    loop {
        if !is_current(&shared, run) {
            return;
        }
        let mut raw = vec![];
        let n = rd.read_until(b'\n', &mut raw).unwrap_or(0);
        if n > 0 && !raw.is_empty() {
            if contains(&raw, b"Uncaught exception") || contains(&raw, b"what()") {
                let text = String::from_utf8_lossy(&raw).to_string();
                let tail: String = text.chars().skip(9).collect::<String>().trim().to_string();
                shared.emit(Event::EngineError { message: format!("KataGo Engine Failed: {tail}"), code: Some("KATAGO-EXCEPTION".into()) });
                return;
            }
            let line = String::from_utf8_lossy(&raw).trim().to_string();
            if iq_common::logs::to_file() {
                eprintln!("katago: {line}");
            }
            let mut st = shared.lock();
            if st.stderr_tail.len() >= STDERR_TAIL {
                st.stderr_tail.pop_front();
            }
            st.stderr_tail.push_back(line);
        } else {
            std::thread::sleep(Duration::from_millis(20));
            if !check_dead(&shared, &p, run) {
                return;
            }
        }
    }
}

fn write_thread(shared: Arc<Shared>, _p: Arc<Proc>, run: u64, mut stdin: std::process::ChildStdin, rx: Receiver<WriteItem>) {
    loop {
        if !is_current(&shared, run) {
            return;
        }
        let item = match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(i) => i,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        shared.queued.fetch_sub(1, Ordering::SeqCst);
        let payload = {
            let mut st = shared.lock();
            if item.generation != st.query_generation {
                continue;
            }
            let mut query = item.query;
            if !query.contains_key("id") {
                st.query_counter += 1;
                let id = format!("QUERY:{}", st.query_counter);
                query.insert("id".into(), json!(id));
            }
            let ponder = query.shift_remove(PONDER_KEY).map(|v| py_truthy(&v)).unwrap_or(false);
            if ponder {
                let pq = st.ponder_query.clone().unwrap_or_default();
                let skip = ["id", "maxVisits", "reportDuringSearchEvery"];
                let differs = query.keys().chain(pq.keys()).filter(|k| !skip.contains(&k.as_str())).any(|k| {
                    let null = Value::Null;
                    !py_eq(pq.get(k).unwrap_or(&null), query.get(k).unwrap_or(&null))
                });
                if differs {
                    stop_pondering_locked(&shared, &mut st);
                    query.insert("maxVisits".into(), json!(PONDER_MAX_VISITS));
                    query.insert("reportDuringSearchEvery".into(), json!(PONDERING_REPORT_DT));
                    st.ponder_query = Some(query.clone());
                } else {
                    continue;
                }
            }
            let terminate = query.get("action").and_then(|a| a.as_str()) == Some("terminate");
            if !terminate {
                let id = query["id"].as_str().unwrap_or("").to_string();
                st.queries.insert(id, (item.pending.unwrap_or_default(), Instant::now()));
            }
            let mut text = py_json_dumps(&Value::Object(query));
            text.push('\n');
            text
        };
        if stdin.write_all(payload.as_bytes()).and_then(|_| stdin.flush()).is_err() {
            return;
        }
    }
}
