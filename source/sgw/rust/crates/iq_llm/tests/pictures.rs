// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::*;
use iq_llm::*;
use serde_json::{json, Value};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nfake picture bytes";

fn scratch(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("iq_llm_pictures_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn schema() -> Value {
    json!({"type": "object", "properties": {"card": {"type": "string", "enum": ["QH", "TS", "unsure"]}}, "required": ["card"]})
}

#[test]
fn the_switch_is_online_by_default_and_read_from_its_own_file() {
    let d = scratch("setting");
    let env = |k: &str| (k == "XDG_CONFIG_HOME").then(|| d.display().to_string());
    assert_eq!(PictureSetting::default().reading, PictureReading::Online);
    assert_eq!(PictureSetting::load_with(&env).reading, PictureReading::Online, "no file: online");
    let p = PictureSetting::path_with(&env).unwrap();
    assert!(p.ends_with("sgw/pictures.toml"));
    PictureSetting { reading: PictureReading::Local }.save(&p).unwrap();
    assert_eq!(PictureSetting::load_with(&env).reading, PictureReading::Local);
    PictureSetting { reading: PictureReading::Off }.save(&p).unwrap();
    assert_eq!(PictureSetting::load_with(&env).reading, PictureReading::Off, "the player's off is kept");
    std::fs::write(&p, "reading = \"OFF\"\n").unwrap();
    assert_eq!(PictureSetting::load_with(&env).reading, PictureReading::Off);
    std::fs::write(&p, "reading = \"sometimes\"\n").unwrap();
    assert_eq!(PictureSetting::load_with(&env).reading, PictureReading::Online, "unclear: the default");
    std::fs::write(&p, "not toml at all [[[").unwrap();
    assert_eq!(PictureSetting::load_with(&env).reading, PictureReading::Online, "unreadable: the default");
    std::fs::write(d.join("sgw/analysis.toml"), "model = \"local\"\n").unwrap();
    std::fs::remove_file(&p).unwrap();
    assert_eq!(PictureSetting::load_with(&env).reading, PictureReading::Online);
    assert_eq!(PictureSetting::load_with(&|_: &str| None).reading, PictureReading::Online);
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn off_sends_nothing() {
    let f = serve(|_, _, _| (200, reply("{\"card\":\"QH\"}")));
    let c = Client::new(Config { base_url: f.base_url.clone(), model: Some("m".into()), timeout_secs: 5, ..Config::default() });
    let req = PictureRequest::new("which card?", vec![PNG.to_vec()], schema());
    let e = c.ask_json_pictures(&req, &PictureSetting { reading: PictureReading::Off }).unwrap_err();
    assert_eq!(e, LlmError::PicturesOff);
    assert_eq!(e.to_string(), "Picture reading is switched off in the settings");
    assert!(f.log.lock().unwrap().is_empty(), "nothing reached the server");
    let bad = PictureRequest::new("x", vec![b"GIF89a".to_vec()], schema());
    assert!(c.ask_json_pictures(&bad, &PictureSetting { reading: PictureReading::Local }).is_err());
    assert!(f.log.lock().unwrap().is_empty());
}

#[test]
fn a_fresh_pc_reads_pictures_online_and_without_a_key_fails_before_any_connection() {
    let d = scratch("fresh");
    let dir = d.display().to_string();
    let env = |k: &str| match k {
        "XDG_CONFIG_HOME" => Some(dir.clone()),
        "SGW_LLM_ONLINE_URL" => Some("http://127.0.0.1:9".to_string()),
        _ => None,
    };
    let setting = PictureSetting::load_with(&env);
    assert_eq!(setting.reading, PictureReading::Online, "no pictures.toml: online");
    let mut cfg = Config::load_with(env);
    cfg.key_env = None;
    assert_eq!(cfg.online_url, "http://127.0.0.1:9");
    assert!(cfg.base_url.contains("127.0.0.1:11435"), "the local model server's usual address, left as it is");
    assert_eq!(cfg.online_key(), None);
    let c = Client::new(cfg.clone());
    let req = PictureRequest::new("which card?", vec![PNG.to_vec()], schema()).with_system("You read playing cards.");
    let t0 = std::time::Instant::now();
    let e = c.ask_json_pictures(&req, &setting).unwrap_err();
    assert_eq!(e, LlmError::NoKey);
    assert!(t0.elapsed() < std::time::Duration::from_secs(1), "no waiting on a network");
    let plain = cfg.plain_error(&e);
    assert!(plain.starts_with("No online model key: put the key in ~/.config/sgw/"), "{plain}");
    assert_eq!(plain.lines().count(), 1);
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn local_pictures_go_as_data_urls_and_answers_are_validated() {
    let f = serve(|_, _, i| (200, reply(if i == 0 { "{\"card\":\"KD\"}" } else { "<think>hm</think>{\"card\":\"TS\"}" })));
    let cfg = Config { base_url: f.base_url.clone(), model: Some("m".into()), timeout_secs: 5, ..Config::default() }.with_backend(Backend::Online);
    let c = Client::new(cfg);
    let req = PictureRequest::new("which card?", vec![PNG.to_vec()], schema()).with_system("You read playing cards.");
    let v = c.ask_json_pictures(&req, &PictureSetting { reading: PictureReading::Local }).unwrap();
    assert_eq!(v, json!({"card": "TS"}));
    let log = f.log.lock().unwrap();
    assert_eq!(log.len(), 2);
    assert!(log[0].0.ends_with("/chat/completions"));
    let msgs = log[0].1["messages"].as_array().unwrap();
    assert_eq!(msgs[0], json!({"role": "system", "content": "You read playing cards."}));
    let parts = msgs[1]["content"].as_array().unwrap();
    assert_eq!(parts[0]["type"], "text");
    assert!(parts[0]["text"].as_str().unwrap().starts_with("which card?"));
    assert_eq!(parts[1]["type"], "image_url");
    assert_eq!(parts[1]["image_url"]["url"], format!("data:image/png;base64,{}", pictures::base64(PNG)));
    let retry = log[1].1["messages"].as_array().unwrap();
    assert!(retry.last().unwrap()["content"].as_str().unwrap().starts_with("Your answer was rejected"));
}

#[test]
fn online_pictures_go_as_base64_blocks_only_when_chosen() {
    let f = serve(|_, _, _| (200, json!({"content": [{"type": "text", "text": "{\"card\":\"QH\"}"}], "stop_reason": "end_turn"})));
    let keys = scratch("key");
    std::fs::write(keys.join(config::KEY_FILE), "test-key\n").unwrap();
    let cfg = Config {
        online_url: f.base_url.trim_end_matches("/v1").to_string(),
        key_dir: Some(keys.clone()),
        key_env: None,
        timeout_secs: 5,
        ..Config::default()
    };
    let c = Client::new(cfg);
    let req = PictureRequest::new("which card?", vec![PNG.to_vec()], schema()).with_system("You read playing cards.");
    let v = c.ask_json_pictures(&req, &PictureSetting { reading: PictureReading::Online }).unwrap();
    assert_eq!(v["card"], "QH");
    let log = f.log.lock().unwrap();
    assert!(log[0].0.ends_with("/v1/messages"));
    let body = &log[0].1;
    assert_eq!(body["system"], "You read playing cards.");
    let parts = body["messages"][0]["content"].as_array().unwrap();
    assert_eq!(parts[0]["type"], "image");
    assert_eq!(parts[0]["source"], json!({"type": "base64", "media_type": "image/png", "data": pictures::base64(PNG)}));
    assert_eq!(parts[1]["type"], "text");
    std::fs::remove_dir_all(&keys).unwrap();
}

#[test]
fn text_requests_are_unchanged() {
    let f = serve(|path, _, _| if path.ends_with("/models") { (200, models(&["m"])) } else { (200, reply("{\"a\":1}")) });
    let c = Client::new(Config { base_url: f.base_url.clone(), timeout_secs: 5, ..Config::default() });
    c.chat(&[Message::system("s"), Message::user("hello")]).unwrap();
    c.ask_json(&Request::new("q", json!({"type": "object"}))).unwrap();
    let log = f.log.lock().unwrap();
    let chats: Vec<&Value> = log.iter().filter(|(p, _)| p.ends_with("chat/completions")).map(|(_, b)| b).collect();
    assert_eq!(chats[0]["messages"], json!([{"role": "system", "content": "s"}, {"role": "user", "content": "hello"}]));
    for b in chats {
        for m in b["messages"].as_array().unwrap() {
            assert!(m["content"].is_string(), "text callers still send plain string content");
        }
    }
}

#[test]
fn base64_matches_the_standard() {
    assert_eq!(pictures::base64(b""), "");
    assert_eq!(pictures::base64(b"f"), "Zg==");
    assert_eq!(pictures::base64(b"fo"), "Zm8=");
    assert_eq!(pictures::base64(b"foo"), "Zm9v");
    assert_eq!(pictures::base64(b"foobar"), "Zm9vYmFy");
}
