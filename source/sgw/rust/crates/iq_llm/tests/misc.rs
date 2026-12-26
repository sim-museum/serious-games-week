// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_llm::*;
use serde_json::json;
use std::collections::HashMap;

fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let m: HashMap<String, String> = pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    move |k| m.get(k).cloned()
}

fn temp_home(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("iq_llm_test_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn config_defaults_when_missing() {
    let home = temp_home("none");
    let c = Config::load_with(env(&[("HOME", home.to_str().unwrap())]));
    assert_eq!(c, Config { backend: Backend::Online, key_dir: Some(home.join(".config/sgw")), key_env: Some("ANTHROPIC_API_KEY".into()), backend_from_setting: true, ..Config::default() });
    assert_eq!(c.base_url, "http://127.0.0.1:11435/v1");
    assert_eq!(c.model, None);
    assert_eq!(c.timeout_secs, 600);
    assert_eq!(c.context_tokens, 32768);
    assert!(c.temperature <= 0.3);
}

#[test]
fn config_from_home_xdg_and_env() {
    let home = temp_home("home");
    let dir = home.join(".config/sgw");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("llm.toml"), "model = \"small\"\ntimeout_secs = 42\napi_key = \"k\"\n").unwrap();
    let c = Config::load_with(env(&[("HOME", home.to_str().unwrap())]));
    assert_eq!((c.model.as_deref(), c.timeout_secs, c.api_key.as_deref()), (Some("small"), 42, Some("k")));
    assert_eq!(c.max_tokens, Config::default().max_tokens);
    let c = Config::load_with(env(&[("HOME", home.to_str().unwrap()), ("IQ_LLM_MODEL", "big"), ("IQ_LLM_BASE_URL", "http://x/v1")]));
    assert_eq!((c.model.as_deref(), c.base_url.as_str()), (Some("big"), "http://x/v1"));
    let xdg = temp_home("xdg");
    std::fs::create_dir_all(xdg.join("sgw")).unwrap();
    std::fs::write(xdg.join("sgw/llm.toml"), "base_url = \"http://xdg/v1\"").unwrap();
    let c = Config::load_with(env(&[("HOME", home.to_str().unwrap()), ("XDG_CONFIG_HOME", xdg.to_str().unwrap())]));
    assert_eq!(c.base_url, "http://xdg/v1");
    assert_eq!(c.model, None);
    std::fs::write(xdg.join("sgw/llm.toml"), "this is = = not toml").unwrap();
    let c = Config::load_with(env(&[("XDG_CONFIG_HOME", xdg.to_str().unwrap())]));
    assert_eq!(c, Config { backend: Backend::Online, key_dir: Some(xdg.join("sgw")), key_env: Some("ANTHROPIC_API_KEY".into()), backend_from_setting: true, ..Config::default() });
}

fn long_transcript(n: usize) -> Transcript {
    let mut t = Transcript::new("bridge", "duplicate, Acol").player("South", "human").note("Dealer: North");
    for i in 1..=n {
        t.event(format!("call number {i} with some padding text to take space"), &[("rule", "something about the rule"), ("dd", "4S makes")]);
    }
    t
}

#[test]
fn transcript_renders_header_and_facts() {
    let t = long_transcript(2);
    let s = t.render();
    assert!(s.starts_with("GAME: bridge\nRULES VARIANT: duplicate, Acol\nPLAYERS:\n- South: human\nDealer: North\n"));
    assert!(s.contains("1. call number 1"));
    assert!(s.contains("   - rule: something about the rule"));
    assert!(!s.contains("omitted"));
}

#[test]
fn transcript_budget_keeps_named_events_and_marks_gaps() {
    let t = long_transcript(60);
    let full = t.render().len();
    let s = t.render_budgeted(full / 4, &[30]);
    assert!(s.len() <= full / 4, "{} > {}", s.len(), full / 4);
    assert!(s.starts_with("GAME: bridge"));
    assert!(s.contains("\n30. call number 30"));
    assert!(s.contains("\n29. ") && s.contains("\n31. "));
    assert!(s.contains("[events 1-") && s.contains("omitted]"));
    assert!(!s.contains("\n1. call number 1 "));
    let s = t.render_budgeted(full / 4, &[]);
    assert!(s.contains("\n60. call number 60"));
    assert!(s.contains("omitted]"));
}

#[test]
fn analysis_prompt_is_narrow_and_budgeted() {
    let cfg = Config { context_tokens: 2000, max_tokens: 500, ..Config::default() };
    let req = AnalysisRequest::new("Role", long_transcript(80), vec![
        Question::new("bid_ok", "Was call 40 consistent with its rule?", json!({"type":"boolean"})).about(&[40]),
        Question::new("why", "Name the rule used", json!({"type":"string"})),
    ]);
    let p = req.prompt(&cfg);
    assert!((estimate_tokens(&p)) < 2000 - 500, "{}", estimate_tokens(&p));
    assert!(p.contains("\n40. call number 40"));
    assert!(p.contains("omitted]"));
    assert!(p.contains("[id: bid_ok] Was call 40") && p.contains("(see event(s) 40)"));
    assert!(p.contains("\"bid_ok\", \"why\""));
    assert!(!p.to_lowercase().contains("what do you think"));
    let schema = req.schema();
    assert_eq!(schema["required"], json!(["bid_ok", "why"]));
    assert!(iq_llm::json::validate(&json!({"bid_ok": true, "why": "x"}), &schema).is_ok());
    assert!(iq_llm::json::validate(&json!({"bid_ok": "yes", "why": "x"}), &schema).is_err());
}

#[test]
fn none_sends_nothing() {
    use std::net::TcpListener;
    let srv = TcpListener::bind("127.0.0.1:0").unwrap();
    srv.set_nonblocking(true).unwrap();
    let url = format!("http://{}/v1", srv.local_addr().unwrap());
    assert_eq!(Backend::parse("none"), Some(Backend::None));
    assert_eq!(Backend::None.word(), "none");
    assert_eq!(Backend::ALL.len(), 3);
    assert!(Backend::None.setting_line().contains("week menu"));
    let home = temp_home("w4none");
    std::fs::create_dir_all(home.join(".config/sgw")).unwrap();
    std::fs::write(home.join(".config/sgw/analysis.toml"), "model = \"none\"\n").unwrap();
    let mut cfg = Config::load_with(env(&[("HOME", home.to_str().unwrap())]));
    assert_eq!(cfg.current_backend(), Backend::None);
    cfg.base_url = url.clone();
    cfg.online_url = url.trim_end_matches("/v1").to_string();
    let client = Client::new(cfg.clone());
    assert_eq!(client.chat(&[Message::user("hi")]), Err(LlmError::Off));
    assert_eq!(client.ask_json(&Request::new("q", json!({"type": "object"}))).unwrap_err(), LlmError::Off);
    let st = client.status();
    assert!(!st.reachable && st.error.is_some());
    let pic = PictureRequest::new("q", vec![], json!({"type": "object"}));
    let on = PictureSetting { reading: PictureReading::Online };
    assert_eq!(client.ask_json_pictures(&pic, &on).unwrap_err(), LlmError::Off);
    assert!(KeepWarm::start(&cfg, "test").is_none(), "no warm-up without a model");
    let plain = cfg.plain_error(&LlmError::Off);
    assert!(plain.contains("No language model is used") && plain.contains("Global settings"), "{plain}");
    let q = Queue::new(Client::new(cfg.clone()));
    assert_eq!(q.submit(vec![Message::user("hi")]).wait().unwrap_err(), LlmError::Off);
    std::thread::sleep(std::time::Duration::from_millis(100));
    assert!(srv.accept().is_err(), "a connection reached the server");
    std::fs::write(home.join(".config/sgw/analysis.toml"), "model = \"local\"\n").unwrap();
    assert_eq!(cfg.current_backend(), Backend::Local);
    let _ = std::fs::remove_dir_all(&home);
}
