// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_ui::{headless, pad, paths, Ctl, MainWindow};
use iq_sgwplay::pads::SharedPads;
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::time::{Duration, Instant};

const PAD1: &str = "evdev:/dev/input/by-id/usb-Pad_one-event-joystick";
const PAD2: &str = "evdev:/dev/input/by-id/usb-Pad_two-event-joystick";

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn env(k: &str) -> String {
    std::env::var(k).unwrap_or_default()
}

fn put(dir: &Path, name: &str, kv: &BTreeMap<String, String>) {
    let text: String = kv.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
    let tmp = dir.join(format!("{name}.tmp"));
    let _ = std::fs::write(&tmp, text);
    let _ = std::fs::rename(&tmp, dir.join(name));
}

fn read_kv(path: &Path) -> BTreeMap<String, String> {
    std::fs::read_to_string(path).unwrap_or_default().lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

struct Parent {
    dir: PathBuf,
    seq: usize,
}

impl Parent {
    fn status(&self, who: &str) -> BTreeMap<String, String> {
        read_kv(&self.dir.join(format!("{who}.txt")))
    }
    fn wait(&self, what: &str, secs: u64, ok: impl Fn(&BTreeMap<String, String>, &BTreeMap<String, String>) -> bool) -> bool {
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_secs(secs) {
            if ok(&self.status("host"), &self.status("copy")) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        println!("     (waited for {what}: host {:?} / copy {:?})", self.status("host"), self.status("copy"));
        false
    }
    fn send(&mut self, line: &str) -> bool {
        self.seq += 1;
        let mut text = std::fs::read_to_string(self.dir.join("cmd.txt")).unwrap_or_default();
        text.push_str(&format!("{} {line}\n", self.seq));
        let tmp = self.dir.join("cmd.tmp");
        let _ = std::fs::write(&tmp, text);
        let _ = std::fs::rename(&tmp, self.dir.join("cmd.txt"));
        let n = self.seq.to_string();
        let done = |kv: &BTreeMap<String, String>| kv.get("seq").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0) >= n.parse::<usize>().unwrap();
        let ok = self.wait(&format!("both windows took {line}"), 20, |h, c| done(h) && done(c));
        std::thread::sleep(Duration::from_millis(400));
        ok
    }
}

fn parent() {
    let mut fails = vec![];
    let home_real = biq_ui::testenv::real_home();
    let base = home_real.join("sgw/out").join(format!("biq_padroute_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let scratch_home = base.join("home");
    std::fs::create_dir_all(&scratch_home).unwrap();
    let envr = paths::find_env().expect("the data folder");
    let mut host = Command::new(std::env::current_exe().unwrap());
    host.env("BIQ_PR_ROLE", "host")
        .env("BIQ_PR_DIR", &base)
        .env("HOME", &scratch_home)
        .env("XDG_CONFIG_HOME", scratch_home.join(".config"))
        .env("XDG_DATA_HOME", scratch_home.join(".local/share"))
        .env("BIQ_DATA_DIR", &envr.data_dir)
        .env("BIQ_LOG_DIR", base.join("log_host"))
        .env("BIQ_CHILD_EXE", std::env::current_exe().unwrap())
        .env("SGW_SCREENS", "2")
        .env("BIQ_LAN", "0")
        .env("BIQ_TRICK_PAUSE_MS", "0")
        .env("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1")
        .env("IQ_LLM_KEEP_WARM", "0")
        .env_remove("SGW_CHILD")
        .env_remove("SGW_PLAN")
        .env_remove("SGW_LOBBY")
        .env_remove("SGW_PAD");
    if let Some(l) = paths::dev_learned_dir() {
        host.env("BIQ_LEARNED_INFER_DIR", l);
    }
    let mut child = host.spawn().expect("spawn the host window");
    let mut p = Parent { dir: base.clone(), seq: 0 };

    let up = p.wait("both windows in the auction", 120, |h, c| h.get("bidding").map(String::as_str) == Some("true") && c.get("bidding").map(String::as_str) == Some("true"));
    check(up, "the host and desk2's copy are at the table, in the auction", &mut fails);
    let c = p.status("copy");
    check(c.get("sgw_pad").map(String::as_str) == Some(PAD2), &format!("desk2's copy was given pad 2 by its node id (SGW_PAD {:?})", c.get("sgw_pad")), &mut fails);
    if up {
        p.send("2 rs");
        let (h, c) = (p.status("host"), p.status("copy"));
        check(c.get("grid").map(String::as_str) == Some("true"), "pad 2's R3 opens the grid in desk2's window (no dead pad)", &mut fails);
        check(h.get("grid").map(String::as_str) == Some("false"), "and not in desk1's window", &mut fails);
        p.send("2 b");
        check(p.status("copy").get("grid").map(String::as_str) == Some("false"), "B closes it", &mut fails);
        p.send("1 rs");
        let (h, c) = (p.status("host"), p.status("copy"));
        check(h.get("grid").map(String::as_str) == Some("false") && c.get("grid").map(String::as_str) == Some("false"), "pad 1 (nobody's) opens no grid", &mut fails);
        let (h, c) = (p.status("host"), p.status("copy"));
        check(h.get("keys").map(String::as_str) == Some("0"), &format!("no pad words in desk1's window ({:?})", h.get("keys_text")), &mut fails);
        check(c.get("keys").is_some_and(|k| k != "0"), "desk2's window shows its pad's commands", &mut fails);
        let (mut checked_host, mut checked_copy) = (false, false);
        let t0 = Instant::now();
        while !(checked_host && checked_copy) && t0.elapsed() < Duration::from_secs(120) {
            let (h, c) = (p.status("host"), p.status("copy"));
            if h.get("bidding").map(String::as_str) != Some("true") {
                break;
            }
            let len = h.get("auction").cloned().unwrap_or_default();
            if h.get("my_turn").map(String::as_str) == Some("true") {
                if !checked_host {
                    p.send("2 x");
                    p.send("2 a");
                    let h2 = p.status("host");
                    check(h2.get("auction") == Some(&len) && h2.get("my_turn").map(String::as_str) == Some("true"), &format!("on desk1's turn pad 2 bids nothing (auction {len} -> {:?})", h2.get("auction")), &mut fails);
                    checked_host = true;
                }
                p.send("host_pass");
                continue;
            }
            if c.get("my_turn").map(String::as_str) == Some("true") {
                p.send("2 x");
                let ok = p.wait("desk2's pass to arrive", 10, |h2, _| h2.get("auction") != Some(&len));
                if !checked_copy {
                    check(ok, "on desk2's turn pad 2 passes for desk2 (the call reaches the host)", &mut fails);
                    checked_copy = true;
                }
                continue;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        check(checked_host && checked_copy, "both turns were seen in the auction", &mut fails);
    }
    let _ = std::fs::write(base.join("stop"), "");
    let t0 = Instant::now();
    while child.try_wait().ok().flatten().is_none() && t0.elapsed() < Duration::from_secs(30) {
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = child.kill();
    let _ = child.wait();
    if fails.is_empty() {
        let _ = std::fs::remove_dir_all(&base);
    }
    println!("{}", if fails.is_empty() { "PADROUTE TEST PASSED" } else { "PADROUTE TEST FAILED" });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}

fn window_main(copy: bool) {
    let dir = PathBuf::from(env("BIQ_PR_DIR"));
    let name = if copy { "copy" } else { "host" };
    let _adapter = headless::install(1400, 860);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    win.window().dispatch_event(slint::platform::WindowEvent::WindowActiveChanged(true));
    let ctl = Ctl::new(&win, paths::find_env(), 11);
    let ids: [&str; 2] = if copy { ["gilrs:1", "gilrs:0"] } else { ["gilrs:0", "gilrs:1"] };
    let pads = SharedPads::new();
    for (id, node, n) in [(ids[0], PAD1, "Pad one"), (ids[1], PAD2, "Pad two")] {
        pads.plug(id, n);
        pads.set_node(id, node);
    }
    pad::set_source(Box::new(pads.clone()));
    if copy {
        assert!(ctl.start_child(iq_sgwplay::local::child_role(7777)), "a copy");
    } else {
        let plan = r#"{"game":"bridgeiq","mode":"local","name":"desk1","seats":[
            {"index":0,"kind":"ai"},
            {"index":1,"kind":"ai"},
            {"index":2,"kind":"here","device":"keyboard","screen":0,"name":"desk1"},
            {"index":3,"kind":"here","device":"gilrs:1","screen":1,"name":"desk2"}]}"#;
        ctl.apply_plan(&iq_sgwplay::seats::plan_from_text(plan).expect("a plan"));
    }
    let sgw_pad = env("SGW_PAD");
    let done_seq = Rc::new(Cell::new(0usize));
    let started = Instant::now();
    let timer = Timer::default();
    let (w, c) = (win.as_weak(), ctl.clone());
    timer.start(TimerMode::Repeated, Duration::from_millis(30), move || {
        let Some(win) = w.upgrade() else { return };
        if dir.join("stop").exists() || started.elapsed() > Duration::from_secs(300) {
            let _ = slint::quit_event_loop();
            return;
        }
        let text = std::fs::read_to_string(dir.join("cmd.txt")).unwrap_or_default();
        for line in text.lines() {
            let mut it = line.split_whitespace();
            let Some(seq) = it.next().and_then(|s| s.parse::<usize>().ok()) else { continue };
            if seq <= done_seq.get() {
                continue;
            }
            match (it.next(), it.next()) {
                (Some("host_pass"), _) => {
                    if !copy {
                        win.invoke_pass();
                    }
                }
                (Some(k), Some(b)) => {
                    let k: usize = k.parse().unwrap_or(1);
                    pads.press(ids[k - 1], b);
                    c.pad_tick(Instant::now());
                }
                _ => {}
            }
            done_seq.set(seq);
        }
        c.pad_tick(Instant::now());
        let mut kv = BTreeMap::new();
        let (phase, _, _) = c.info();
        let (grid, auction) = {
            let s = c.shared.lock().unwrap();
            (s.pad.layer.as_ref().is_some_and(|d| d.grid_open()), s.game.as_ref().map_or(0, |g| g.board.auction.len()))
        };
        let keys: Vec<String> = win.get_pad_keys().iter().chain(win.get_pad_keys2().iter()).map(|k| format!("{} {}", k.key, k.text)).collect();
        kv.insert("seq".to_string(), done_seq.get().to_string());
        kv.insert("bidding".into(), (phase == Some(biq_core::game::Phase::Bidding)).to_string());
        kv.insert("my_turn".into(), (phase == Some(biq_core::game::Phase::Bidding) && win.get_bidding_open() && win.get_can_pass()).to_string());
        kv.insert("auction".into(), auction.to_string());
        kv.insert("grid".into(), grid.to_string());
        kv.insert("keys".into(), keys.len().to_string());
        kv.insert("keys_text".into(), keys.join(" | "));
        kv.insert("sgw_pad".into(), sgw_pad.clone());
        put(&dir, &format!("{name}.txt"), &kv);
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    if !copy {
        c_stop(&ctl);
    }
    biq_core::game::exit_clean(0);
}

fn c_stop(ctl: &Ctl) {
    ctl.stop_children();
}

fn main() {
    biq_ui::testenv::isolate();
    if let Some(role) = iq_sgwplay::local::child_role(7777) {
        biq_ui::local::isolate_child(&role);
        window_main(true);
    } else if env("BIQ_PR_ROLE") == "host" {
        window_main(false);
    } else {
        parent();
    }
}
