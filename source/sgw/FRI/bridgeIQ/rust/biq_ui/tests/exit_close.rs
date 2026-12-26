// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn run_child(how: &str, watchdog_s: &str) -> (Option<i32>, Duration, String) {
    let home = std::env::temp_dir().join(format!("biq_exit_close_{how}_{}", std::process::id()));
    let logs = home.join("biq_log");
    std::fs::create_dir_all(&logs).unwrap();
    let t0 = Instant::now();
    let mut child = Command::new(std::env::current_exe().unwrap())
        .env("BIQ_EXIT_CHILD", "1")
        .env("BIQ_EXIT_TEST", how)
        .env("BIQ_EXIT_WATCHDOG_S", watchdog_s)
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env("XDG_DATA_HOME", home.join(".local/share"))
        .env("XDG_CACHE_HOME", home.join(".cache"))
        .env("BIQ_LOG_DIR", &logs)
        .env("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1")
        .env("IQ_LLM_KEEP_WARM", "0")
        .env_remove("SGW_SMOKE")
        .env_remove("SGW_PLAN")
        .env_remove("SGW_LOBBY")
        .env_remove("SGW_CHILD")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run the child");
    let end = t0 + Duration::from_secs(60);
    let status = loop {
        if let Some(st) = child.try_wait().unwrap() {
            break Some(st);
        }
        if Instant::now() > end {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let took = t0.elapsed();
    let mut err = String::new();
    if let Some(mut e) = child.stderr.take() {
        use std::io::Read;
        let _ = e.read_to_string(&mut err);
    }
    let _ = std::fs::remove_dir_all(&home);
    (status.and_then(|s| s.code()), took, err)
}

fn main() {
    biq_ui::testenv::isolate();
    if std::env::var_os("BIQ_EXIT_CHILD").is_some() {
        let _win = biq_ui::headless::install(1060, 720);
        std::process::exit(biq_ui::run());
    }
    let mut fails = 0;
    let mut check = |ok: bool, what: &str, err: &str| {
        println!("{} {what}", if ok { "ok  " } else { "FAIL" });
        if !ok {
            fails += 1;
            eprintln!("child stderr:\n{err}");
        }
    };
    let (code, took, err) = run_child("close", "50");
    check(code == Some(0) && took < Duration::from_secs(20), &format!("the close box ends the program with a tool window open (exit {code:?} after {took:?})"), &err);
    check(!err.contains("had not ended"), "... by itself, not by the watchdog", &err);
    let (code, took, err) = run_child("stuck", "3");
    check(code == Some(0) && took < Duration::from_secs(20), &format!("a blocked teardown is ended by the watchdog (exit {code:?} after {took:?})"), &err);
    check(err.contains("had not ended"), "the watchdog says so on stderr", &err);
    if fails > 0 {
        std::process::exit(1);
    }
    println!("exit_close PASSED");
}
