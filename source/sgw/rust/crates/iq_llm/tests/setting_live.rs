// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_llm::{Backend, Client, Config};

fn scratch() -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("iq_llm_setting_live_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("sgw")).unwrap();
    d
}

#[test]
fn a_changed_setting_applies_without_a_restart() {
    let xdg = scratch();
    let x = xdg.to_string_lossy().to_string();
    let env = |k: &str| (k == "XDG_CONFIG_HOME").then(|| x.clone());
    let setting = xdg.join("sgw/analysis.toml");
    std::fs::write(&setting, "model = \"local\"\n").unwrap();
    let cfg = Config::load_with(env);
    assert_eq!(cfg.backend, Backend::Local);
    let client = Client::new(cfg.clone());
    assert_eq!(client.writer(), Backend::Local.writer());
    std::fs::write(&setting, "model = \"online\"\n").unwrap();
    assert_eq!(cfg.current_backend(), Backend::Online);
    assert_eq!(client.writer(), Backend::Online.writer(), "the next answer names the online model");
    let st = client.status();
    assert!(!st.reachable && st.error.is_some(), "{st:?}");
    std::fs::remove_file(&setting).unwrap();
    assert_eq!(cfg.current_backend(), Backend::Local);
    std::fs::write(&setting, "model = \"online\"\n").unwrap();
    assert_eq!(cfg.clone().with_backend(Backend::Local).current_backend(), Backend::Local);
    let forced = Config::load_with(|k: &str| match k {
        "XDG_CONFIG_HOME" => Some(x.clone()),
        "SGW_LLM" => Some("local".into()),
        _ => None,
    });
    assert_eq!(forced.current_backend(), Backend::Local);
    let _ = std::fs::remove_dir_all(&xdg);
}
