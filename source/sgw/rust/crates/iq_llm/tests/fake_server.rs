// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::*;
use iq_llm::*;
use serde_json::{json, Value};
use std::time::Duration;

fn cfg(f: &Fake) -> Config {
    Config { base_url: f.base_url.clone(), timeout_secs: 5, ..Config::default() }
}

fn std_handler(path: &str, body: &Value, i: usize) -> (u16, Value) {
    if path.ends_with("/models") {
        return (200, models(&["first-model", "second"]));
    }
    let last = body["messages"].as_array().unwrap().last().unwrap()["content"].as_str().unwrap().to_string();
    (200, reply(&format!("<think>pondering {i}</think>echo: {}", &last[..4.min(last.len())])))
}

#[test]
fn chat_strips_think_and_picks_default_model() {
    let f = serve(std_handler);
    let c = Client::new(cfg(&f));
    let out = c.chat(&[Message::user("hello there")]).unwrap();
    assert_eq!(out, "echo: hell");
    let log = f.log.lock().unwrap();
    let chat = log.iter().find(|(p, _)| p.ends_with("chat/completions")).unwrap();
    assert_eq!(chat.1["model"], "first-model");
    assert_eq!(chat.1["temperature"].as_f64().unwrap() as f32, 0.2);
}

#[test]
fn configured_model_skips_listing() {
    let f = serve(std_handler);
    let c = Client::new(Config { model: Some("mine".into()), ..cfg(&f) });
    c.chat(&[Message::user("x")]).unwrap();
    let log = f.log.lock().unwrap();
    assert!(log.iter().all(|(p, _)| !p.ends_with("/models")));
    assert_eq!(log[0].1["model"], "mine");
}

#[test]
fn status_lists_models() {
    let f = serve(std_handler);
    let st = Client::new(cfg(&f)).status();
    assert!(st.reachable);
    assert_eq!(st.models, vec!["first-model", "second"]);
    assert_eq!(st.chosen_model.as_deref(), Some("first-model"));
    let st = Client::new(Config { model: Some("second".into()), ..cfg(&f) }).status();
    assert_eq!(st.chosen_model.as_deref(), Some("second"));
}

#[test]
fn status_unreachable() {
    let st = Client::new(Config { base_url: "http://127.0.0.1:1/v1".into(), timeout_secs: 2, ..Config::default() }).status();
    assert!(!st.reachable);
    assert!(st.error.is_some());
}

fn schema() -> Value {
    json!({"type":"object","required":["verdict","score"],"properties":{
        "verdict":{"type":"string","enum":["good","bad"]},"score":{"type":"integer"}}})
}

#[test]
fn ask_json_success_sends_schema() {
    let f = serve(|p, _, _| {
        if p.ends_with("/models") { return (200, models(&["m"])); }
        (200, reply("Here you go:\n```json\n{\"verdict\":\"good\",\"score\":7,}\n```"))
    });
    let v = Client::new(cfg(&f)).ask_json(&Request::new("rate it", schema())).unwrap();
    assert_eq!(v, json!({"verdict":"good","score":7}));
    let log = f.log.lock().unwrap();
    let body = &log.iter().find(|(p, _)| p.ends_with("chat/completions")).unwrap().1;
    assert_eq!(body["response_format"]["type"], "json_schema");
    assert_eq!(body["response_format"]["json_schema"]["schema"], schema());
    assert!(body["messages"][0]["content"].as_str().unwrap().contains("\"verdict\""));
}

#[test]
fn ask_json_retries_with_error_fed_back() {
    let f = serve(|p, _, i| {
        if p.ends_with("/models") { return (200, models(&["m"])); }
        if i == 0 { (200, reply("{\"verdict\":\"maybe\",\"score\":1}")) } else { (200, reply("{\"verdict\":\"bad\",\"score\":2}")) }
    });
    let v = Client::new(cfg(&f)).ask_json(&Request::new("rate it", schema())).unwrap();
    assert_eq!(v["verdict"], "bad");
    let log = f.log.lock().unwrap();
    let second = log.iter().filter(|(p, _)| p.ends_with("chat/completions")).nth(1).unwrap();
    let msgs = second.1["messages"].as_array().unwrap();
    assert_eq!(msgs.len(), 3);
    assert!(msgs[2]["content"].as_str().unwrap().contains("$.verdict"));
}

#[test]
fn ask_json_gives_up_after_retries() {
    let f = serve(|p, _, _| {
        if p.ends_with("/models") { return (200, models(&["m"])); }
        (200, reply("{\"verdict\":\"good\"}"))
    });
    let mut r = Request::new("rate it", schema());
    r.max_retries = 1;
    match Client::new(cfg(&f)).ask_json(&r) {
        Err(LlmError::Invalid { attempts, reason, .. }) => {
            assert_eq!(attempts, 2);
            assert!(reason.contains("score"));
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(f.log.lock().unwrap().iter().filter(|(p, _)| p.ends_with("chat/completions")).count(), 2);
}

#[test]
fn ask_json_no_json_at_all() {
    let f = serve(|p, _, _| if p.ends_with("/models") { (200, models(&["m"])) } else { (200, reply("I cannot say.")) });
    let mut r = Request::new("x", schema());
    r.max_retries = 0;
    assert!(matches!(Client::new(cfg(&f)).ask_json(&r), Err(LlmError::Invalid { .. })));
}

#[test]
fn timeout_and_http_errors() {
    let f = serve(|p, _, _| {
        if p.ends_with("/models") { return (200, models(&["m"])); }
        sleep_ms(2500);
        (200, reply("late"))
    });
    let c = Client::new(Config { timeout_secs: 1, ..cfg(&f) });
    assert_eq!(c.chat(&[Message::user("x")]), Err(LlmError::Timeout));
    let f = serve(|_, _, _| (500, json!({"error":"boom"})));
    let c = Client::new(Config { model: Some("m".into()), ..cfg(&f) });
    assert!(matches!(c.chat(&[Message::user("x")]), Err(LlmError::Http { status: 500, .. })));
}

#[test]
fn reasoning_only_is_empty_reply() {
    let f = serve(|p, _, _| if p.ends_with("/models") { (200, models(&["m"])) } else { (200, reply("<think>only thoughts</think>")) });
    assert_eq!(Client::new(cfg(&f)).chat(&[Message::user("x")]), Err(LlmError::EmptyReply));
}

#[test]
fn queue_orders_requests_and_cancels() {
    let f = serve(|p, body, _| {
        if p.ends_with("/models") { return (200, models(&["m"])); }
        let q = body["messages"][0]["content"].as_str().unwrap().to_string();
        if q == "slow" { sleep_ms(400); }
        (200, reply(&format!("done {q}")))
    });
    let q = Queue::new(Client::new(cfg(&f)));
    let t1 = q.submit(vec![Message::user("slow")]);
    let t2 = q.submit(vec![Message::user("second")]);
    let t3 = q.submit(vec![Message::user("third")]);
    let t4 = q.submit(vec![Message::user("fourth")]);
    assert!(t1.try_result().is_none());
    t3.cancel();
    assert_eq!(t3.wait(), Err(LlmError::Cancelled));
    assert_eq!(t4.wait().unwrap(), json!("done fourth"));
    assert_eq!(t1.wait().unwrap(), json!("done slow"));
    assert_eq!(t2.wait().unwrap(), json!("done second"));
    let order: Vec<String> = f.log.lock().unwrap().iter()
        .filter(|(p, _)| p.ends_with("chat/completions"))
        .map(|(_, b)| b["messages"][0]["content"].as_str().unwrap().to_string()).collect();
    assert_eq!(order, ["slow", "second", "fourth"]);
    assert_eq!(t2.try_result().unwrap().unwrap(), json!("done second"));
    let _ = Duration::from_secs(0);
}

#[test]
fn analysis_through_queue() {
    let f = serve(|p, _, _| {
        if p.ends_with("/models") { return (200, models(&["m"])); }
        (200, reply("{\"q1\":\"yes\",\"q2\":3}"))
    });
    let mut t = Transcript::new("bridge", "duplicate");
    t.event("South bids 1NT", &[("rule", "15-17 balanced")]);
    let req = AnalysisRequest::new("You are a bridge checker.", t, vec![
        Question::new("q1", "Is the bid right?", json!({"type":"string","enum":["yes","no"]})).about(&[1]),
        Question::new("q2", "Rate 1-5", json!({"type":"integer"})),
    ]);
    let q = Queue::new(Client::new(cfg(&f)));
    let v = q.submit(req).wait().unwrap();
    assert_eq!(v, json!({"q1":"yes","q2":3}));
}

#[test]
fn reasoning_effort_sent_and_cut_off_reply_asked_again_without() {
    let f = serve(|p, _, i| {
        if p.ends_with("/models") {
            (200, models(&["m"]))
        } else if i == 0 {
            (200, json!({"choices": [{"message": {"role": "assistant", "content": ""}, "finish_reason": "length"}]}))
        } else {
            (200, reply("4"))
        }
    });
    let mut low = cfg(&f);
    low.reasoning_effort = Some("low".into());
    let c = Client::new(low);
    assert_eq!(c.chat(&[Message::user("x")]).unwrap(), "4");
    let log = f.log.lock().unwrap();
    let chats: Vec<&Value> = log.iter().filter(|(p, _)| p.ends_with("chat/completions")).map(|(_, b)| b).collect();
    assert_eq!(chats.len(), 2);
    assert_eq!(chats[0]["reasoning_effort"], "low");
    assert_eq!(chats[1]["reasoning_effort"], "none");
}

#[test]
fn empty_reply_without_cut_off_is_not_retried() {
    let f = serve(|p, _, _| if p.ends_with("/models") { (200, models(&["m"])) } else { (200, reply("")) });
    let c = Client::new(cfg(&f));
    assert!(matches!(c.chat(&[Message::user("x")]), Err(LlmError::EmptyReply)));
    assert_eq!(f.log.lock().unwrap().iter().filter(|(p, _)| p.ends_with("chat/completions")).count(), 1);
}

#[test]
fn reasoning_effort_default_is_none() {
    let f = serve(|p, _, _| if p.ends_with("/models") { (200, models(&["m"])) } else { (200, reply("ok")) });
    let c = Client::new(cfg(&f));
    c.chat(&[Message::user("x")]).unwrap();
    let log = f.log.lock().unwrap();
    let chat = log.iter().find(|(p, _)| p.ends_with("chat/completions")).unwrap();
    assert_eq!(chat.1["reasoning_effort"], "none");
}
