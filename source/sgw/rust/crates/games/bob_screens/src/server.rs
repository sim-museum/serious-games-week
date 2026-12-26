// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::io::{Read, Write};
#[cfg(not(unix))]
use crate::nounix::{UnixListener, UnixStream};
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::sync::Arc;
use std::time::Duration;

use crate::core::{Act, Core, UiCmd, User};
use crate::proto::MAX_LINE;

pub fn log(s: &str) {
    eprintln!("[bob_screens] {s}");
}

pub fn serve(path: &Path, once: bool, cmds: Sender<UiCmd>, users: Receiver<User>, stop: Arc<AtomicBool>) -> std::io::Result<()> {
    let _ = std::fs::remove_file(path);
    let l = UnixListener::bind(path)?;
    l.set_nonblocking(true)?;
    log(&format!("listening on {}", path.display()));
    while !stop.load(Ordering::Relaxed) {
        match l.accept() {
            Ok((s, _)) => {
                log("BoB connected");
                connection(s, &cmds, &users, &stop);
                log("BoB disconnected");
                if once {
                    break;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => return Err(e),
        }
    }
    let _ = std::fs::remove_file(path);
    Ok(())
}

fn run_acts(acts: Vec<Act>, s: &mut UnixStream, cmds: &Sender<UiCmd>) -> bool {
    let mut keep = true;
    for a in acts {
        match a {
            Act::Send(line) => {
                log(&format!("send {}", line.trim_end().chars().take(160).collect::<String>()));
                if s.write_all(line.as_bytes()).is_err() {
                    keep = false;
                }
            }
            Act::Ui(c) => {
                if let UiCmd::Open { id, data } = &c {
                    log(&format!("open {} id={id}", data.name()));
                }
                let _ = cmds.send(c);
            }
            Act::Close => keep = false,
        }
    }
    keep
}

fn connection(mut s: UnixStream, cmds: &Sender<UiCmd>, users: &Receiver<User>, stop: &AtomicBool) {
    let _ = s.set_read_timeout(Some(Duration::from_millis(20)));
    let mut core = Core::new();
    let mut buf: Vec<u8> = vec![];
    let mut chunk = [0u8; 8192];
    while users.try_recv().is_ok() {}
    'conn: while !stop.load(Ordering::Relaxed) {
        match s.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(_) => break,
        }
        while let Some(p) = buf.iter().position(|b| *b == b'\n') {
            let raw: Vec<u8> = buf.drain(..=p).collect();
            let text = String::from_utf8_lossy(&raw[..raw.len() - 1]).into_owned();
            let text = text.trim_end_matches('\r');
            if text.is_empty() {
                continue;
            }
            log(&format!("recv {}", text.chars().take(300).collect::<String>()));
            if !run_acts(core.on_line(text), &mut s, cmds) {
                break 'conn;
            }
        }
        if buf.len() > MAX_LINE {
            let acts = core.on_line(&"x".repeat(MAX_LINE + 1));
            run_acts(acts, &mut s, cmds);
            break;
        }
        loop {
            match users.try_recv() {
                Ok(u) => {
                    if !run_acts(core.on_user(u), &mut s, cmds) {
                        break 'conn;
                    }
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => break 'conn,
            }
        }
    }
    let _ = run_acts(core.on_disconnect(), &mut s, cmds);
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Auto {
    Ok { delay_ms: u64 },
    Cancel,
    Silent,
}

impl Auto {
    pub fn parse(s: &str) -> Option<Auto> {
        let s = s.trim();
        if s == "cancel" {
            Some(Auto::Cancel)
        } else if s == "silent" {
            Some(Auto::Silent)
        } else if s == "ok" {
            Some(Auto::Ok { delay_ms: 0 })
        } else {
            s.strip_prefix("ok:").and_then(|d| d.parse().ok()).map(|delay_ms| Auto::Ok { delay_ms })
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AutoOpts {
    pub action: Option<String>,
    pub sets: Vec<(String, String)>,
    pub dontshow: Option<bool>,
    pub only: Option<String>,
    pub events: Vec<(Option<String>, serde_json::Value)>,
    pub live_ms: Option<u64>,
}

pub fn event_applies(only: Option<&str>, name: &str, nth: usize) -> bool {
    match only.map(|o| o.split_once('#')) {
        None => true,
        Some(Some((n, k))) => n == name && k.parse::<usize>().ok() == Some(nth),
        Some(None) => only == Some(name),
    }
}

pub fn allowed_actions(data: &crate::proto::ScreenData) -> &'static [&'static str] {
    use crate::proto::ScreenData;
    match data {
        ScreenData::EndDay(_) | ScreenData::Orders(_) => &["continue"],
        ScreenData::Debrief(d) if d.campaign && (d.report || d.diarytab) => &["map", "analyse", "report", "diary"],
        ScreenData::Debrief(d) if d.report || d.diarytab => &["ok", "viewreplay", "savereplay", "analyse", "report", "diary"],
        ScreenData::Debrief(d) if d.campaign && d.analyse => &["map", "analyse"],
        ScreenData::Debrief(d) if d.campaign => &["map"],
        ScreenData::Debrief(d) if d.view && d.analyse => &["ok", "viewreplay", "savereplay", "analyse"],
        ScreenData::Debrief(d) if d.view => &["ok", "viewreplay", "savereplay"],
        ScreenData::Debrief(d) if d.replay && d.analyse => &["ok", "savereplay", "analyse"],
        ScreenData::Debrief(d) if d.replay => &["ok", "savereplay"],
        ScreenData::Debrief(d) if d.analyse => &["ok", "analyse"],
        ScreenData::Debrief(_) => &["ok"],
        ScreenData::PlanResults(_) => &["ok", "back"],
        ScreenData::Briefing(_) => &["fly", "back", "config", "return"],
        ScreenData::Directives(d) if d.name == "msgbox" => &["b0", "b1", "b2", "b3", "b4", "b5", "b6", "b7", "b8", "b9", "esc"],
        ScreenData::Directives(d) if d.live => &["close"],
        ScreenData::Table(_) | ScreenData::Thumbnail(_) => &["close"],
        ScreenData::Directives(d) if d.commander => &["accept", "back"],
        ScreenData::Directives(_) => &["ok"],
        ScreenData::Intercept(_) => &["ok", "fly", "task", "decline"],
    }
}

fn auto_value(v: &str) -> serde_json::Value {
    match v {
        "true" => serde_json::json!(true),
        "false" => serde_json::json!(false),
        n => n.parse::<i64>().map(|n| serde_json::json!(n)).unwrap_or_else(|_| serde_json::json!(n)),
    }
}

pub fn auto_answer(data: &crate::proto::ScreenData, o: &AutoOpts) -> (String, serde_json::Map<String, serde_json::Value>) {
    auto_answer_nth(data, o, 0)
}

pub fn auto_answer_nth(data: &crate::proto::ScreenData, o: &AutoOpts, n: usize) -> (String, serde_json::Map<String, serde_json::Value>) {
    use crate::proto::ScreenData;
    let wanted = o.action.as_deref().and_then(|a| match a.split_once('=') {
        Some((scr, act)) => (scr == data.name()).then(|| act.to_string()),
        None => Some(a.to_string()),
    });
    let wanted = wanted.map(|w| {
        let v: Vec<&str> = w.split(',').collect();
        v.get(n).or(v.last()).map_or(String::new(), |s| s.to_string())
    });
    let action = wanted.filter(|a| allowed_actions(data).contains(&a.as_str())).unwrap_or_else(|| data.ok_action().to_string());
    let mut extra = serde_json::Map::new();
    match data {
        ScreenData::Directives(d) if action == "accept" => {
            let mut settings = d.settings();
            for (k, v) in &o.sets {
                settings.insert(k.clone(), auto_value(v));
            }
            extra.insert("settings".into(), serde_json::Value::Object(settings));
        }
        ScreenData::Briefing(b) => {
            let n = |k: &str, d: usize| o.sets.iter().find(|(x, _)| x == k).and_then(|(_, v)| v.parse::<usize>().ok()).unwrap_or(d);
            extra.insert("unit".into(), serde_json::json!(n("unit", b.selected)));
            extra.insert("seat".into(), serde_json::json!(n("seat", b.seat)));
        }
        ScreenData::Intercept(i) => {
            extra.insert("dontshow".into(), serde_json::json!(o.dontshow.unwrap_or(i.dontshow)));
        }
        _ => {}
    }
    (action, extra)
}

pub fn auto_replies(auto: Auto, opts: AutoOpts, cmds: Receiver<UiCmd>, users: Sender<User>) {
    let mut opened: std::collections::HashMap<&'static str, usize> = Default::default();
    let mut live_opened: std::collections::HashMap<&'static str, usize> = Default::default();
    while let Ok(c) = cmds.recv() {
        if let UiCmd::Update { id, data } = &c {
            log(&format!("auto: update id={id} for {}", data.name()));
        }
        if let UiCmd::Open { id, data } = c {
            let auto = match &opts.only {
                Some(n) if n != data.name() => Auto::Ok { delay_ms: 0 },
                _ => auto,
            };
            if matches!(auto, Auto::Ok { .. }) && data.is_live() {
                let (users, opts, name) = (users.clone(), opts.clone(), data.name());
                let nth = {
                    let n = live_opened.entry(name).or_insert(0);
                    *n += 1;
                    *n
                };
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(300));
                    for (only, ev) in &opts.events {
                        if event_applies(only.as_deref(), name, nth) {
                            log(&format!("auto event id={id} {ev}"));
                            let _ = users.send(User::Event { id, event: ev.clone() });
                            std::thread::sleep(Duration::from_millis(500));
                        }
                    }
                    std::thread::sleep(Duration::from_millis(opts.live_ms.unwrap_or(1500)));
                    log(&format!("auto reply close id={id}"));
                    let _ = users.send(User::Result { id, action: "close".into(), extra: Default::default() });
                });
                continue;
            }
            match auto {
                Auto::Ok { delay_ms } => {
                    std::thread::sleep(Duration::from_millis(delay_ms));
                    let n = opened.entry(data.name()).or_insert(0);
                    let (action, extra) = auto_answer_nth(&data, &opts, *n);
                    *n += 1;
                    log(&format!("auto reply {action} id={id}"));
                    let _ = users.send(User::Result { id, action, extra });
                }
                Auto::Cancel => {
                    log(&format!("auto cancel id={id}"));
                    let _ = users.send(User::Cancel { id });
                }
                Auto::Silent => log(&format!("auto: silent id={id}")),
            }
        }
    }
}

pub fn run_auto(path: &Path, once: bool, auto: Auto, stop: Arc<AtomicBool>) -> std::io::Result<()> {
    run_auto_with(path, once, auto, AutoOpts::default(), stop)
}

pub fn run_auto_with(path: &Path, once: bool, auto: Auto, opts: AutoOpts, stop: Arc<AtomicBool>) -> std::io::Result<()> {
    let (ctx, crx) = std::sync::mpsc::channel();
    let (utx, urx) = std::sync::mpsc::channel();
    let t = std::thread::spawn(move || auto_replies(auto, opts, crx, utx));
    let r = serve(path, once, ctx, urx, stop);
    let _ = t.join();
    r
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::{sample, ScreenData};

    #[test]
    fn an_event_goes_to_every_live_screen_to_one_screen_or_to_its_nth_opening() {
        assert!(event_applies(None, "route", 3));
        assert!(event_applies(Some("route"), "route", 1) && event_applies(Some("route"), "route", 2));
        assert!(!event_applies(Some("route"), "waypoint", 1));
        assert!(event_applies(Some("route#2"), "route", 2));
        assert!(!event_applies(Some("route#2"), "route", 1) && !event_applies(Some("route#2"), "route", 3));
        assert!(!event_applies(Some("route#2"), "waypoint", 2));
        assert!(!event_applies(Some("route#x"), "route", 1));
        let a = |v: &[&str]| crate::app::parse_args(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>(), &|_| None);
        let o = a(&["--event", r#"route#2={"kind":"action","key":"wpinsert","id":1001}"#]).unwrap();
        assert_eq!(o.auto_opts.events, vec![(Some("route#2".to_string()), serde_json::json!({"kind": "action", "key": "wpinsert", "id": 1001}))]);
        let o = a(&["--event", r#"{"kind":"tab","index":0}"#, "--event", r#"thumbnail={"kind":"point","x":1,"y":2}"#]).unwrap();
        assert_eq!(o.auto_opts.events[0].0, None);
        assert_eq!(o.auto_opts.events[1].0.as_deref(), Some("thumbnail"));
        assert!(a(&["--event", r#"route#0={"kind":"tab","index":0}"#]).is_err(), "N counts from 1");
        assert!(a(&["--event", r#"route#a={"kind":"tab","index":0}"#]).is_err());
        for n in ["waypoint", "pageform", "unitpick", "targetpick", "thumbnail"] {
            let d = ScreenData::parse(n, &sample(n).unwrap()).unwrap();
            assert!(d.is_live(), "{n}");
            assert_eq!(allowed_actions(&d), &["close"], "{n}");
        }
    }

    #[test]
    fn an_action_list_answers_each_opening_of_the_screen_in_turn() {
        let mut j = sample("debrief").unwrap();
        j["view"] = serde_json::json!(true);
        let d = ScreenData::parse("debrief", &j).unwrap();
        let o = AutoOpts { action: Some("debrief=viewreplay,savereplay,ok".into()), ..AutoOpts::default() };
        let got: Vec<String> = (0..4).map(|n| auto_answer_nth(&d, &o, n).0).collect();
        assert_eq!(got, ["viewreplay", "savereplay", "ok", "ok"]);
        assert_eq!(auto_answer(&d, &o).0, "viewreplay");
        let held = ScreenData::parse("debrief", &sample("debrief").unwrap()).unwrap();
        assert_eq!(auto_answer(&held, &o).0, "ok", "View held back: not allowed, so the OK answer");
        let c = ScreenData::parse("campdebrief", &sample("campdebrief").unwrap()).unwrap();
        assert_eq!(auto_answer(&c, &AutoOpts { action: Some("viewreplay".into()), ..AutoOpts::default() }).0, "map", "not allowed there: its OK");
        let an = AutoOpts { action: Some("analyse,ok".into()), ..AutoOpts::default() };
        assert_eq!(auto_answer(&held, &an).0, "ok", "not offered: OK");
        assert_eq!(auto_answer(&c, &an).0, "map");
        let mut j = sample("debrief").unwrap();
        j["analyse"] = serde_json::json!(true);
        let qa = ScreenData::parse("debrief", &j).unwrap();
        assert_eq!((0..2).map(|n| auto_answer_nth(&qa, &an, n).0).collect::<Vec<_>>(), ["analyse", "ok"]);
        let mut j = sample("campdebrief").unwrap();
        j["analyse"] = serde_json::json!(true);
        let ca = ScreenData::parse("campdebrief", &j).unwrap();
        let anc = AutoOpts { action: Some("campdebrief=analyse,map".into()), ..AutoOpts::default() };
        assert_eq!((0..2).map(|n| auto_answer_nth(&ca, &anc, n).0).collect::<Vec<_>>(), ["analyse", "map"]);
    }
}
