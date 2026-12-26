// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::process::Command;

fn main() {
    biq_ui::testenv::isolate();
    if std::env::var_os("BIQ_SMOKE_CHILD").is_some() {
        let _win = biq_ui::headless::install(1060, 720);
        std::process::exit(biq_ui::run());
    }
    let home = std::env::temp_dir().join(format!("biq_smoke_line_{}", std::process::id()));
    let logs = home.join("biq_log");
    std::fs::create_dir_all(&logs).unwrap();
    let out = Command::new(std::env::current_exe().unwrap())
        .env("BIQ_SMOKE_CHILD", "1")
        .env("SGW_SMOKE", "1")
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env("XDG_DATA_HOME", home.join(".local/share"))
        .env("XDG_CACHE_HOME", home.join(".cache"))
        .env("BIQ_LOG_DIR", &logs)
        .env("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1")
        .env("IQ_LLM_KEEP_WARM", "0")
        .env_remove("SGW_PLAN")
        .env_remove("SGW_LOBBY")
        .env_remove("SGW_CHILD")
        .output()
        .expect("run the child");
    let err = String::from_utf8_lossy(&out.stderr);
    let _ = std::fs::remove_dir_all(&home);
    let mut fails = 0;
    let mut check = |ok: bool, what: &str| {
        println!("{} {what}", if ok { "ok  " } else { "FAIL" });
        if !ok {
            fails += 1;
        }
    };
    check(out.status.code() == Some(0), &format!("SGW_SMOKE exits 0 (got {:?})", out.status.code()));
    check(err.lines().any(|l| l.trim() == "biq: smoke ok"), "SGW_SMOKE prints the line 'biq: smoke ok' on stderr");
    if fails > 0 {
        eprintln!("child stderr:\n{err}");
        std::process::exit(1);
    }
    println!("smoke_line PASSED");
}
