// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use bob_screens::fake_bob::FakeBob;
use bob_screens::proto::{self, ToBob, SCREENS};
use bob_screens::server::{run_auto_with, Auto, AutoOpts};
use serde_json::json;

struct Bed {
    dir: PathBuf,
    sock: PathBuf,
    stop: Arc<AtomicBool>,
    t: Option<std::thread::JoinHandle<()>>,
}

impl Bed {
    fn new(tag: &str, auto: Auto) -> Bed {
        Bed::with(tag, auto, AutoOpts::default())
    }

    fn with(tag: &str, auto: Auto, opts: AutoOpts) -> Bed {
        let dir = std::env::temp_dir().join(format!("bobs_proto_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let sock = dir.join("s.sock");
        let stop = Arc::new(AtomicBool::new(false));
        let (s2, st2) = (sock.clone(), stop.clone());
        let t = std::thread::spawn(move || {
            run_auto_with(&s2, false, auto, opts, st2).unwrap();
        });
        Bed { dir, sock, stop, t: Some(t) }
    }

    fn bob(&self) -> FakeBob {
        let b = FakeBob::connect(&self.sock, Duration::from_secs(5)).expect("connect");
        b.timeout(Duration::from_secs(5));
        b
    }
}

impl Drop for Bed {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.t.take() {
            let _ = t.join();
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn err_code(m: Option<ToBob>) -> String {
    match m {
        Some(ToBob::Error { code, .. }) => code,
        other => panic!("wanted an error, got {other:?}"),
    }
}

#[test]
fn hello_then_each_screen_round_trips_with_its_ok_action() {
    let bed = Bed::new("rt", Auto::Ok { delay_ms: 0 });
    let mut b = bed.bob();
    match b.hello(0, Some(-1)) {
        Some(ToBob::Hello { version: 1, screens }) => assert_eq!(screens, SCREENS),
        other => panic!("{other:?}"),
    }
    for (n, want) in [("enddayreview", "continue"), ("orders", "continue"), ("debrief", "ok")] {
        let (id, r) = b.open_sample(n);
        assert_eq!(r, Some(ToBob::Result { id, action: want.into(), extra: Default::default() }), "{n}");
    }
}

#[test]
fn the_replies_echo_rising_ids_and_a_second_connection_works_after_the_first() {
    let bed = Bed::new("ids", Auto::Ok { delay_ms: 0 });
    {
        let mut b = bed.bob();
        b.hello(0, Some(-1)).unwrap();
        let (a, _) = b.open_sample("orders");
        let (c, _) = b.open_sample("orders");
        assert_eq!((a, c), (1, 2));
    }
    let mut b = bed.bob();
    b.hello(0, Some(-1)).unwrap();
    let (id, r) = b.open_sample("debrief");
    assert_eq!(r, Some(ToBob::Result { id, action: "ok".into(), extra: Default::default() }));
}

#[test]
fn cancel_reaches_bob() {
    let bed = Bed::new("cancel", Auto::Cancel);
    let mut b = bed.bob();
    b.hello(0, Some(-1)).unwrap();
    let (id, r) = b.open_sample("enddayreview");
    assert_eq!(r, Some(ToBob::Cancel { id }));
}

#[test]
fn a_timeout_on_bobs_side_is_a_close_the_screens_acknowledge_and_then_a_new_screen_opens() {
    let bed = Bed::new("timeout", Auto::Silent);
    let mut b = bed.bob();
    b.hello(0, Some(-1)).unwrap();
    b.timeout(Duration::from_millis(300));
    let (id, r) = b.open_sample("orders");
    assert!(r.is_none(), "silent: no answer within BoB's timeout");
    b.timeout(Duration::from_secs(5));
    b.send_raw(&proto::enc_close(id, "timeout")).unwrap();
    assert_eq!(b.recv(), Some(ToBob::Closed { id }));
    b.timeout(Duration::from_millis(300));
    let (id2, r2) = b.open_sample("debrief");
    assert!(id2 > id && r2.is_none(), "opened without a busy error");
    b.timeout(Duration::from_secs(5));
    b.send_raw(&proto::enc_close(id2, "exit")).unwrap();
    assert_eq!(b.recv(), Some(ToBob::Closed { id: id2 }));
}

#[test]
fn errors_for_a_bad_screen_bad_data_and_a_busy_screen_keep_the_connection() {
    let bed = Bed::new("errors", Auto::Silent);
    let mut b = bed.bob();
    b.hello(0, Some(-1)).unwrap();
    let id = b.open("map", 0, &serde_json::json!({}));
    let e = b.recv();
    assert!(matches!(&e, Some(ToBob::Error { id: Some(i), code, .. }) if *i == id && code == "bad_screen"), "{e:?}");
    let id = b.open("orders", 0, &serde_json::json!({"date": "x"}));
    let e = b.recv();
    assert!(matches!(&e, Some(ToBob::Error { id: Some(i), code, message }) if *i == id && code == "bad_data" && message.contains("raids")), "{e:?}");
    b.timeout(Duration::from_millis(300));
    let first = b.open("orders", 0, &proto::sample("orders").unwrap());
    assert!(b.recv().is_none());
    b.timeout(Duration::from_secs(5));
    let second = b.open("debrief", 0, &proto::sample("debrief").unwrap());
    let e = b.recv();
    assert!(matches!(&e, Some(ToBob::Error { id: Some(i), code, .. }) if *i == second && code == "busy"), "{e:?}");
    b.send_raw(&proto::enc_close(first, "fallback")).unwrap();
    assert_eq!(b.recv(), Some(ToBob::Closed { id: first }));
    b.send_raw("{\"id\":50,\"event\":{\"select\":1}}\n").unwrap();
    assert_eq!(err_code(b.recv()), "unsupported");
}

#[test]
fn a_first_line_that_is_not_a_hello_gets_a_protocol_error_and_the_socket_closes() {
    let bed = Bed::new("first", Auto::Ok { delay_ms: 0 });
    let mut b = bed.bob();
    b.send_raw(&proto::enc_screen(1, "orders", 0, &proto::sample("orders").unwrap())).unwrap();
    assert_eq!(err_code(b.recv()), "protocol");
    assert!(b.recv().is_none(), "closed");
    let mut b = bed.bob();
    b.send_raw("this is not json\n").unwrap();
    assert_eq!(err_code(b.recv()), "protocol");
    assert!(b.recv().is_none());
}

#[test]
fn version_zero_is_refused_and_a_line_over_the_limit_is_too_long() {
    let bed = Bed::new("version", Auto::Ok { delay_ms: 0 });
    let mut b = bed.bob();
    b.send_raw("{\"hello\":{\"from\":\"bob\",\"version\":0}}\n").unwrap();
    assert_eq!(err_code(b.recv()), "version");
    assert!(b.recv().is_none());
    let mut b = bed.bob();
    b.hello(0, Some(-1)).unwrap();
    let big = format!("{{\"id\":1,\"screen\":\"orders\",\"data\":{{\"x\":\"{}\"}}}}\n", "a".repeat(proto::MAX_LINE));
    b.send_raw(&big).unwrap();
    assert_eq!(err_code(b.recv()), "too_long");
    assert!(b.recv().is_none());
}

#[test]
fn bob_saying_bye_ends_the_connection_and_a_new_bob_can_connect() {
    let bed = Bed::new("bye", Auto::Ok { delay_ms: 0 });
    let mut b = bed.bob();
    b.hello(0, Some(-1)).unwrap();
    b.send_raw(&proto::enc_bye()).unwrap();
    assert!(b.recv().is_none());
    let mut b = bed.bob();
    assert!(b.hello(0, Some(-1)).is_some());
}

fn settings_of(r: Option<ToBob>) -> (String, serde_json::Map<String, serde_json::Value>) {
    match r {
        Some(ToBob::Result { action, extra, .. }) => (action, extra.get("settings").and_then(|s| s.as_object()).cloned().unwrap_or_default()),
        other => panic!("wanted a result, got {other:?}"),
    }
}

#[test]
fn the_hello_lists_the_forty_two_screens() {
    let bed = Bed::new("six", Auto::Silent);
    let mut b = bed.bob();
    match b.hello(0, Some(-1)) {
        Some(ToBob::Hello { version: 1, screens }) => {
            assert_eq!(screens.len(), 42);
            for n in ["waypoint", "unitpick", "targetpick", "thumbnail", "pageform", "seats", "flight", "textentry", "task", "taskunits", "msgbox", "diary", "tote", "timecontrol", "message", "rafdirectives", "lwdirectives", "intercept", "planresults", "briefing", "campdebrief", "squadlist", "geschwaderlist", "squadrondetails", "bases", "weather", "logbook", "targetlist", "missionfolder", "hostiles", "acalloc", "review", "mapfilter", "loadsave", "strip", "zoomlevel", "dossier", "route", "takeover"] {
                assert!(screens.iter().any(|s| s == n), "{n}");
            }
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn commander_directives_come_back_as_accept_with_every_setting() {
    for (n, key) in [("rafdirectives", "rafdirectives"), ("lwdirectives", "lwdirectives")] {
        let bed = Bed::new(n, Auto::Ok { delay_ms: 0 });
        let mut b = bed.bob();
        b.hello(0, Some(-1)).unwrap();
        let (_, r) = b.open_sample_as(n, key);
        let (action, set) = settings_of(r);
        assert_eq!(action, "accept", "{n}");
        let want = match proto::ScreenData::parse(n, &proto::sample(key).unwrap()).unwrap() {
            proto::ScreenData::Directives(d) => d.settings(),
            _ => unreachable!(),
        };
        assert_eq!(set, want, "{n}: the default answer sends the settings as offered");
        assert!(set.len() > 15);
    }
}

#[test]
fn changed_settings_and_back_and_a_pilot_ok_round_trip() {
    let opts = AutoOpts { sets: vec![("rest_avail".into(), "3".into()), ("auto_scramble".into(), "true".into()), ("unit_size".into(), "2".into())], ..Default::default() };
    let bed = Bed::with("sets", Auto::Ok { delay_ms: 0 }, opts);
    let mut b = bed.bob();
    b.hello(0, Some(-1)).unwrap();
    let (_, r) = b.open_sample("rafdirectives");
    let (action, set) = settings_of(r);
    assert_eq!(action, "accept");
    assert_eq!((set["rest_avail"].clone(), set["auto_scramble"].clone(), set["unit_size"].clone()), (json!(3), json!(true), json!(2)));
    assert_eq!(set["rest_cat"], json!(1), "the others go back as offered");
    let (id, r) = b.open_sample_as("rafdirectives", "rafdirectives_pilot");
    assert_eq!(r, Some(ToBob::Result { id, action: "ok".into(), extra: Default::default() }));
    let (id, r) = b.open_sample_as("lwdirectives", "lwdirectives_pilot");
    assert_eq!(r, Some(ToBob::Result { id, action: "ok".into(), extra: Default::default() }));
    let bed = Bed::with("back", Auto::Ok { delay_ms: 0 }, AutoOpts { action: Some("back".into()), ..Default::default() });
    let mut b = bed.bob();
    b.hello(0, Some(-1)).unwrap();
    let (id, r) = b.open_sample("lwdirectives");
    assert_eq!(r, Some(ToBob::Result { id, action: "back".into(), extra: Default::default() }));
}

#[test]
fn the_intercept_offer_answers_each_action_and_the_dont_show_flag() {
    for act in ["ok", "fly", "task", "decline"] {
        let bed = Bed::with(act, Auto::Ok { delay_ms: 0 }, AutoOpts { action: Some(act.into()), dontshow: Some(true), ..Default::default() });
        let mut b = bed.bob();
        b.hello(0, Some(-1)).unwrap();
        let (id, r) = b.open_sample("intercept");
        let Some(ToBob::Result { id: rid, action, extra }) = r else { panic!("{r:?}") };
        assert_eq!((rid, action.as_str()), (id, act));
        assert_eq!(extra["dontshow"], json!(true));
    }
    let bed = Bed::new("icancel", Auto::Cancel);
    let mut b = bed.bob();
    b.hello(0, Some(-1)).unwrap();
    let (id, r) = b.open_sample("intercept");
    assert_eq!(r, Some(ToBob::Cancel { id }), "cancel hands the offer to BoB's own dialog");
}

#[test]
fn the_countdown_is_bobs_a_close_with_timeout_hides_the_offer_and_the_screen_is_free_again() {
    let bed = Bed::new("itimeout", Auto::Silent);
    let mut b = bed.bob();
    b.hello(0, Some(-1)).unwrap();
    b.timeout(Duration::from_millis(300));
    let (id, r) = b.open_sample("intercept");
    assert!(r.is_none());
    b.timeout(Duration::from_secs(5));
    b.send_raw(&proto::enc_close(id, "timeout")).unwrap();
    assert_eq!(b.recv(), Some(ToBob::Closed { id }));
    b.timeout(Duration::from_millis(300));
    let (_, r2) = b.open_sample_as("rafdirectives", "rafdirectives");
    assert!(r2.is_none(), "a directives screen opens straight after, no busy error");
}

#[test]
fn bad_directives_and_intercept_data_are_bad_data_with_the_row_named() {
    let bed = Bed::new("baddir", Auto::Silent);
    let mut b = bed.bob();
    b.hello(0, Some(-1)).unwrap();
    let mut d = proto::sample("rafdirectives").unwrap();
    d["sections"][0]["rows"][1]["value"] = json!(500);
    let id = b.open("rafdirectives", 0, &d);
    let e = b.recv();
    assert!(matches!(&e, Some(ToBob::Error { id: Some(i), code, message }) if *i == id && code == "bad_data" && message.contains("rest_avail")), "{e:?}");
    let mut d = proto::sample("lwdirectives").unwrap();
    d["sections"][1]["rows"][0]["key"] = json!("airfields.ju88");
    let id = b.open("lwdirectives", 0, &d);
    let e = b.recv();
    assert!(matches!(&e, Some(ToBob::Error { id: Some(i), code, message }) if *i == id && code == "bad_data" && message.contains("duplicate key airfields.ju88")), "{e:?}");
    let id = b.open("intercept", 0, &json!({"n": 0, "of": 1, "text": "x", "countdown": 5}));
    let e = b.recv();
    assert!(matches!(&e, Some(ToBob::Error { id: Some(i), code, .. }) if *i == id && code == "bad_data"), "{e:?}");
    let id = b.open("rafdirectives", 0, &proto::sample("lwdirectives").unwrap());
    let e = b.recv();
    assert!(matches!(&e, Some(ToBob::Error { id: Some(i), code, message }) if *i == id && code == "bad_data" && message.contains("side")), "{e:?}");
}

#[test]
fn an_action_that_does_not_fit_the_screen_is_not_sent_and_for_limits_the_mode_to_one_screen() {
    let bed = Bed::with("fit", Auto::Ok { delay_ms: 0 }, AutoOpts { action: Some("fly".into()), ..Default::default() });
    let mut b = bed.bob();
    b.hello(0, Some(-1)).unwrap();
    let (_, r) = b.open_sample("rafdirectives");
    assert_eq!(settings_of(r).0, "accept");
    let (_, r) = b.open_sample("intercept");
    assert!(matches!(r, Some(ToBob::Result { ref action, .. }) if action == "fly"));
    let bed = Bed::with("for", Auto::Cancel, AutoOpts { only: Some("intercept".into()), ..Default::default() });
    let mut b = bed.bob();
    b.hello(0, Some(-1)).unwrap();
    let (_, r) = b.open_sample("rafdirectives");
    assert_eq!(settings_of(r).0, "accept");
    let (id, r) = b.open_sample("intercept");
    assert_eq!(r, Some(ToBob::Cancel { id }));
}

#[test]
fn the_slice_3_screens_answer_with_their_own_actions_and_extra_fields() {
    let bed = Bed::new("s3", Auto::Ok { delay_ms: 0 });
    let mut b = bed.bob();
    b.hello(0, Some(-1)).unwrap();
    for (n, want) in [("planresults", "ok"), ("campdebrief", "map")] {
        let (id, r) = b.open_sample(n);
        assert_eq!(r, Some(ToBob::Result { id, action: want.into(), extra: Default::default() }), "{n}");
    }
    let (id, r) = b.open_sample("briefing");
    let mut extra = serde_json::Map::new();
    extra.insert("unit".into(), json!(0));
    extra.insert("seat".into(), json!(0));
    assert_eq!(r, Some(ToBob::Result { id, action: "fly".into(), extra }), "the briefing's unit and seat go back");
}

#[test]
fn headless_action_and_set_choose_the_back_of_the_plan_and_the_unit_and_seat() {
    let opts = AutoOpts { action: Some("back".into()), ..Default::default() };
    let bed = Bed::with("s3back", Auto::Ok { delay_ms: 0 }, opts);
    let mut b = bed.bob();
    b.hello(0, Some(-1)).unwrap();
    let (id, r) = b.open_sample("planresults");
    assert_eq!(r, Some(ToBob::Result { id, action: "back".into(), extra: Default::default() }));
    drop(b);
    let opts = AutoOpts { sets: vec![("unit".into(), "2".into()), ("seat".into(), "1".into())], ..Default::default() };
    let bed = Bed::with("s3set", Auto::Ok { delay_ms: 0 }, opts);
    let mut b = bed.bob();
    b.hello(0, Some(-1)).unwrap();
    let (id, r) = b.open_sample("briefing");
    match r {
        Some(ToBob::Result { id: i, action, extra }) => {
            assert_eq!((i, action.as_str()), (id, "fly"));
            assert_eq!((extra["unit"].clone(), extra["seat"].clone()), (json!(2), json!(1)));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_plan_of_nothing_and_a_replaced_intercept_are_valid() {
    let bed = Bed::new("s3b", Auto::Silent);
    let mut b = bed.bob();
    b.hello(0, Some(-1)).unwrap();
    b.timeout(Duration::from_millis(300));
    let mut d = proto::sample("planresults").unwrap();
    d["rows"] = json!([]);
    let id = b.open("planresults", 0, &d);
    assert!(b.recv().is_none(), "an empty plan is accepted and waits for the player (no error)");
    b.timeout(Duration::from_secs(5));
    b.send_raw(&proto::enc_close(id, "fallback")).unwrap();
    assert_eq!(b.recv(), Some(ToBob::Closed { id }));
    let mut i = proto::sample("intercept").unwrap();
    i["of"] = json!(3);
    let id2 = b.open("intercept", 60, &i);
    assert!(id2 > id);
    b.timeout(Duration::from_millis(300));
    assert!(b.recv().is_none());
}

#[test]
fn an_action_can_be_aimed_at_one_screen() {
    let opts = AutoOpts { action: Some("planresults=back".into()), ..Default::default() };
    let bed = Bed::with("aim", Auto::Ok { delay_ms: 0 }, opts);
    let mut b = bed.bob();
    b.hello(0, Some(-1)).unwrap();
    let (id, r) = b.open_sample("planresults");
    assert_eq!(r, Some(ToBob::Result { id, action: "back".into(), extra: Default::default() }));
    let (id, r) = b.open_sample("orders");
    assert_eq!(r, Some(ToBob::Result { id, action: "continue".into(), extra: Default::default() }), "other screens answer as usual");
    let (id, r) = b.open_sample("briefing");
    assert!(matches!(r, Some(ToBob::Result { id: i, ref action, .. }) if i == id && action == "fly"));
}

#[test]
fn a_live_screen_sends_events_takes_updates_and_is_closed_by_the_player_or_by_bob() {
    let events = vec![(Some("squadlist".to_string()), json!({"kind": "filter", "key": "ac", "value": 1}))];
    let bed = Bed::with("live", Auto::Ok { delay_ms: 0 }, AutoOpts { events, live_ms: Some(400), ..AutoOpts::default() });
    let mut b = bed.bob();
    b.hello(0, Some(-1));
    let data = proto::sample("squadlist").unwrap();
    let id = b.open_live("squadlist", &data);
    match b.recv() {
        Some(ToBob::Event { id: i, event }) => {
            assert_eq!(i, id);
            assert_eq!(event, json!({"kind": "filter", "key": "ac", "value": 1}));
        }
        other => panic!("wanted the filter event, got {other:?}"),
    }
    b.update(id, &json!({"side": "raf"}));
    assert_eq!(err_code(b.recv()), "bad_data");
    let mut d2 = data.clone();
    d2["filters"][0]["value"] = json!(1);
    b.update(id, &d2);
    match b.recv() {
        Some(ToBob::Result { id: i, action, .. }) => assert_eq!((i, action.as_str()), (id, "close")),
        other => panic!("wanted the close, got {other:?}"),
    }
    let id2 = b.open_live("squadlist", &data);
    let _ = b.send_raw(&proto::enc_close(id2, "dialog"));
    assert_eq!(b.recv(), Some(ToBob::Closed { id: id2 }));
    let id3 = b.open_live("squadrondetails", &proto::sample("squadrondetails").unwrap());
    match b.recv() {
        Some(ToBob::Result { id: i, action, .. }) => assert_eq!((i, action.as_str()), (id3, "close")),
        other => panic!("wanted the details' close, got {other:?}"),
    }
}

#[test]
fn the_map_dialogs_samples_open_and_a_modal_screen_takes_no_update() {
    let bed = Bed::new("mapdlg", Auto::Silent);
    let mut b = bed.bob();
    match b.hello(0, Some(-1)) {
        Some(ToBob::Hello { screens, .. }) => assert_eq!(screens.len(), 42),
        other => panic!("{other:?}"),
    }
    for n in ["bases", "bases_lw", "geschwaderlist", "squadrondetails", "weather", "logbook", "targetlist", "targetlist_raf", "missionfolder", "missionfolder_raf", "hostiles", "review", "review_raf", "acalloc", "acalloc_lw", "mapfilter", "mapfilter_lw", "loadsave", "loadsave_raf", "strip", "strip_raf", "zoomlevel", "dossier", "dossier_raf", "route", "route_raf", "takeover", "timecontrol", "message", "diary", "tote", "task", "taskunits", "textentry", "flight", "flight_lw", "seats", "waypoint", "unitpick", "targetpick", "thumbnail", "pageform"] {
        let name = n.trim_end_matches("_lw").trim_end_matches("_raf");
        let id = b.open_live(name, &proto::sample(n).unwrap());
        b.timeout(Duration::from_millis(300));
        assert!(b.recv().is_none(), "{n} opens without an error");
        let _ = b.send_raw(&proto::enc_close(id, "dialog"));
        b.timeout(Duration::from_secs(5));
        assert_eq!(b.recv(), Some(ToBob::Closed { id }));
    }
    let (id, _) = b.open_sample_as("orders", "orders");
    b.update(id, &proto::sample("orders").unwrap());
    assert_eq!(err_code(b.recv()), "unsupported");
    let mut bad = proto::sample("squadlist").unwrap();
    bad["tabs"][0]["rows"][0]["cells"] = json!(["only one"]);
    let _ = b.send_raw(&proto::enc_close(id, "fallback"));
    assert_eq!(b.recv(), Some(ToBob::Closed { id }));
    b.open_live("squadlist", &bad);
    assert_eq!(err_code(b.recv()), "bad_data");
}

#[test]
fn item_29_screens_are_live_send_their_row_events_and_close() {
    let events = vec![
        (Some("logbook".to_string()), json!({"kind": "open", "id": 2})),
        (Some("targetlist".to_string()), json!({"kind": "action", "key": "authorize", "id": 1202})),
    ];
    let bed = Bed::with("item29", Auto::Ok { delay_ms: 0 }, AutoOpts { events, live_ms: Some(300), ..AutoOpts::default() });
    let mut b = bed.bob();
    b.hello(0, Some(-1));
    for (name, want) in [("weather", None), ("logbook", Some(json!({"kind": "open", "id": 2}))), ("targetlist", Some(json!({"kind": "action", "key": "authorize", "id": 1202})))] {
        let data = proto::sample(name).unwrap();
        let id = b.open_live(name, &data);
        if let Some(w) = want {
            match b.recv() {
                Some(ToBob::Event { id: i, event }) => assert_eq!((i, event), (id, w), "{name}"),
                other => panic!("{name}: wanted the event, got {other:?}"),
            }
            b.update(id, &data);
        }
        match b.recv() {
            Some(ToBob::Result { id: i, action, .. }) => assert_eq!((i, action.as_str()), (id, "close"), "{name}"),
            other => panic!("{name}: wanted the close, got {other:?}"),
        }
    }
}

#[test]
fn item_29_sprint_2_screens_send_their_events_and_take_updates() {
    let events = vec![
        (Some("missionfolder".to_string()), json!({"kind": "action", "key": "delete", "id": 3})),
        (Some("hostiles".to_string()), json!({"kind": "action", "key": "patrol", "id": 1})),
        (Some("acalloc".to_string()), json!({"kind": "set", "key": "required_1", "value": 9})),
        (Some("mapfilter".to_string()), json!({"kind": "set", "key": "convoys", "value": false})),
    ];
    let bed = Bed::with("item29b", Auto::Ok { delay_ms: 0 }, AutoOpts { events, live_ms: Some(300), ..AutoOpts::default() });
    let mut b = bed.bob();
    b.hello(0, Some(-1));
    for (name, want) in [
        ("missionfolder", Some(json!({"kind": "action", "key": "delete", "id": 3}))),
        ("hostiles", Some(json!({"kind": "action", "key": "patrol", "id": 1}))),
        ("review", None),
        ("acalloc", Some(json!({"kind": "set", "key": "required_1", "value": 9}))),
        ("mapfilter", Some(json!({"kind": "set", "key": "convoys", "value": false}))),
    ] {
        let data = proto::sample(name).unwrap();
        let id = b.open_live(name, &data);
        if let Some(w) = want {
            match b.recv() {
                Some(ToBob::Event { id: i, event }) => assert_eq!((i, event), (id, w), "{name}"),
                other => panic!("{name}: wanted the event, got {other:?}"),
            }
            b.update(id, &data);
        }
        match b.recv() {
            Some(ToBob::Result { id: i, action, .. }) => assert_eq!((i, action.as_str()), (id, "close"), "{name}"),
            other => panic!("{name}: wanted the close, got {other:?}"),
        }
    }
}

#[test]
fn item_29_sprint_3_screens_send_their_events_and_take_updates() {
    let events = vec![
        (Some("loadsave".to_string()), json!({"kind": "action", "key": "save", "id": 0})),
        (Some("strip".to_string()), json!({"kind": "button", "key": "pause"})),
        (Some("squadrondetails".to_string()), json!({"kind": "button", "key": "sqdiary"})),
    ];
    let bed = Bed::with("item29c", Auto::Ok { delay_ms: 0 }, AutoOpts { events, live_ms: Some(300), ..AutoOpts::default() });
    let mut b = bed.bob();
    b.hello(0, Some(-1));
    for (name, want) in [
        ("loadsave", json!({"kind": "action", "key": "save", "id": 0})),
        ("strip", json!({"kind": "button", "key": "pause"})),
        ("squadrondetails", json!({"kind": "button", "key": "sqdiary"})),
    ] {
        let data = proto::sample(name).unwrap();
        let id = b.open_live(name, &data);
        match b.recv() {
            Some(ToBob::Event { id: i, event }) => assert_eq!((i, event), (id, want), "{name}"),
            other => panic!("{name}: wanted the event, got {other:?}"),
        }
        b.update(id, &data);
        match b.recv() {
            Some(ToBob::Result { id: i, action, .. }) => assert_eq!((i, action.as_str()), (id, "close"), "{name}"),
            other => panic!("{name}: wanted the close, got {other:?}"),
        }
    }
}
