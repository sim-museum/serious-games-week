// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::*;
use iq_llm::warm::{marker_path, native_root, request_body, KeepWarm};
use iq_llm::Config;
use serde_json::json;
use std::time::{Duration, Instant};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn stub() -> Fake {
    serve(|path, _body, _| match path {
        "/api/version" => (200, json!({"version": "0.0.0"})),
        "/v1/models" => (200, models(&["first-model", "second"])),
        "/api/generate" => (200, json!({"model": "m", "done": true, "done_reason": "load"})),
        _ => (404, json!({})),
    })
}

fn generates(f: &Fake) -> Vec<serde_json::Value> {
    f.log.lock().unwrap().iter().filter(|(p, _)| p == "/api/generate").map(|(_, b)| b.clone()).collect()
}

fn wait_until(secs: u64, cond: impl Fn() -> bool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(secs) {
        if cond() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    cond()
}

#[test]
fn root_and_body() {
    assert_eq!(native_root("http://127.0.0.1:11435/v1"), "http://127.0.0.1:11435");
    assert_eq!(native_root("http://127.0.0.1:11435/v1/"), "http://127.0.0.1:11435");
    assert_eq!(native_root("http://host:8080"), "http://host:8080");
    assert_eq!(request_body("m"), json!({"model": "m", "keep_alive": "20m"}));
    assert_eq!(iq_llm::warm::INTERVAL, Duration::from_secs(300));
}

#[test]
fn warm_up_then_heartbeats_then_stop_on_drop() {
    let _s = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let f = stub();
    let cfg = Config { base_url: f.base_url.clone(), model: Some("the-model".into()), ..Config::default() };
    let t0 = Instant::now();
    let kw = KeepWarm::start_with(&cfg, "test-game", Duration::from_millis(300)).expect("on by default");
    assert!(t0.elapsed() < Duration::from_millis(50), "start never blocks");
    assert!(wait_until(5, || generates(&f).len() >= 3), "warm-up and two heartbeats");
    let marker = marker_path().expect("a home");
    assert!(marker.to_string_lossy().ends_with(&format!(".cache/sgw/llm-keepwarm.{}", std::process::id())));
    assert_eq!(std::fs::read_to_string(&marker).unwrap().trim(), "test-game", "the marker names the game");
    let g = generates(&f);
    assert!(g.iter().all(|b| *b == json!({"model": "the-model", "keep_alive": "20m"})), "{g:?}");
    assert!(g.len() <= 3 + (t0.elapsed().as_millis() / 300) as usize);
    let before = generates(&f).len();
    drop(kw);
    assert!(!marker.exists(), "the marker goes with the heartbeat");
    let after = generates(&f);
    assert_eq!(after.len(), before + 1, "one release request on drop: {after:?}");
    assert_eq!(after[before], json!({"model": "the-model", "keep_alive": 0}));
    std::thread::sleep(Duration::from_millis(100));
    let n = generates(&f).len();
    std::thread::sleep(Duration::from_millis(800));
    assert_eq!(generates(&f).len(), n, "no heartbeat after drop");
}

#[test]
fn another_open_game_keeps_the_model() {
    let _s = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let f = stub();
    let cfg = Config { base_url: f.base_url.clone(), model: Some("the-model".into()), ..Config::default() };
    let kw = KeepWarm::start_with(&cfg, "poker", Duration::from_secs(60)).unwrap();
    assert!(wait_until(5, || !generates(&f).is_empty()), "warm-up");
    let dir = marker_path().unwrap().parent().unwrap().to_path_buf();
    let (live, stale) = (dir.join("llm-keepwarm.1"), dir.join("llm-keepwarm.4194303"));
    std::fs::write(&live, "kramnik\n").unwrap();
    std::fs::write(&stale, "old\n").unwrap();
    assert_eq!(iq_llm::warm::other_holders(&dir), vec![1]);
    drop(kw);
    std::fs::remove_file(&live).unwrap();
    std::fs::remove_file(&stale).unwrap();
    assert!(generates(&f).iter().all(|b| b["keep_alive"] == "20m"), "kept: {:?}", generates(&f));
}

#[test]
fn no_model_named_uses_the_first_listed() {
    let _s = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let f = stub();
    let cfg = Config { base_url: f.base_url.clone(), model: None, ..Config::default() };
    let _kw = KeepWarm::start_with(&cfg, "g", Duration::from_secs(60)).unwrap();
    assert!(wait_until(5, || !generates(&f).is_empty()));
    assert_eq!(generates(&f)[0]["model"], "first-model");
}

#[test]
fn no_server_means_nothing() {
    let _s = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let cfg = Config { base_url: "http://127.0.0.1:9/v1".into(), model: Some("m".into()), ..Config::default() };
    let t0 = Instant::now();
    let kw = KeepWarm::start_with(&cfg, "g", Duration::from_millis(50)).unwrap();
    assert!(wait_until(5, || kw.finished()), "the thread ends quietly");
    assert_eq!(kw.sent(), 0);
    assert!(!marker_path().unwrap().exists(), "no marker without a server");
    assert!(t0.elapsed() < Duration::from_secs(5));
}

#[test]
fn switched_off() {
    let cfg = Config { keep_warm: false, ..Config::default() };
    assert!(KeepWarm::start(&cfg, "g").is_none());
    for (v, on) in [("0", false), ("off", false), ("false", false), ("1", true), ("yes", true)] {
        let c = Config::load_with(|k| match k {
            "IQ_LLM_KEEP_WARM" => Some(v.to_string()),
            _ => None,
        });
        assert_eq!(c.keep_warm, on, "{v}");
    }
    assert!(Config::load_with(|_| None).keep_warm, "on by default");
}
