// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::bots::make_random_bot_lineup;
use poker::game::Player;
use poker::net::client::{Client, ClientEvent};
use poker::net::guest::{Guest, caller};
use poker::net::host::{Host, Turn};
use poker::net::protocol::*;
use poker::net::server::{Server, ServerEvent};
use poker::rng::PyRandom;
use poker::window::{Start, Window};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
const PY: &str = "/home/user/sgw/MON/pokerIQ/venv/bin/python";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn corpus() -> Vec<Value> {
    let text = std::fs::read_to_string(root().join("tools/poker/net_wire_corpus.jsonl")).unwrap();
    text.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("pnet_{}_{}", std::process::id(), name));
    let _ = std::fs::create_dir_all(&d);
    d
}

fn free_port() -> u16 {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    l.local_addr().unwrap().port()
}

fn py_cmd(script: &str, args: &[String], home: &PathBuf) -> Command {
    let mut c = Command::new(PY);
    c.arg(root().join("tools/poker_ui").join(script)).args(args);
    c.env("SGW_OFF", "1").env("QT_QPA_PLATFORM", "offscreen").env("HOME", home).env("XDG_CONFIG_HOME", home);
    c.stdout(Stdio::null()).stderr(Stdio::null());
    c
}

fn have_py() -> bool {
    let ok = std::path::Path::new(PY).exists();
    if !ok {
        eprintln!("SKIP: {PY} not found");
    }
    ok
}

fn s(x: &str) -> String {
    x.to_string()
}
fn v(a: &[&str]) -> Vec<String> {
    a.iter().map(|x| s(x)).collect()
}

fn build(name: &str) -> Msg {
    match name {
        "connect_request" => make_connect_request("Ünï \"q\"", "abc123", "ff"),
        "connect_request_empty" => make_connect_request("", "", ""),
        "connect_accept" => make_connect_accept("1a2b3c4d", "Table \u{2665}"),
        "reject_full" => make_connect_reject("Table is full.", "full"),
        "reject_nocode" => make_connect_reject("x", ""),
        "hand_analysis" => make_hand_analysis(vec![json!({"player": "A", "seat": 1, "text": "é\n"})], 7),
        "tom_advice" => make_tom_advice("Raise 3x", "AA, KK", 4),
        "tom_advice_default" => make_tom_advice("a", "", -1),
        "seat_list" => make_seat_list(&[(0, Some(s("Host"))), (1, None), (2, Some(s("Bot"))), (5, Some(s("Zoë")))]),
        "seat_request" => make_seat_request(3),
        "seat_confirm" => make_seat_confirm(3),
        "hole" => make_hole_cards(&v(&["As", "Td"])),
        "community" => make_community_cards(&v(&["7c", "8d", "Qh"]), "Flop"),
        "action_request_int" => make_action_request(3, &["fold", "call", "raise"], json!(2), json!(4), json!(200), json!(3)),
        "action_request_float" => make_action_request(3, &["check", "raise"], json!(0.0), json!(2.5), json!(198.25), json!(1e16)),
        "action_request_tiny" => make_action_request(0, &["check"], json!(1e-5), json!(0.1 + 0.2), json!(123456789.0), json!(1e22)),
        "player_action" => make_player_action("raise", json!(12.5)),
        "player_action_default" => make_player_action("fold", json!(0)),
        "action_broadcast" => make_action_broadcast(2, "Loose Bruce", "check", json!(0), json!(10)),
        "action_broadcast_f" => make_action_broadcast(3, "Gus", "call", json!(0.0), json!(5)),
        "hand_start" => make_hand_start(1, 0, (1, 2), &[(0, 200), (1, 199), (2, 198), (3, 200), (4, 200), (5, 200)]),
        "hand_end" => make_hand_end(&[2], 10, &[(0, v(&["Qc", "4d"])), (2, v(&["Qs", "8h"]))], None),
        "hand_end_summary" => make_hand_end(
            &[1, 2],
            40,
            &[(1, v(&["Ah", "Kd"]))],
            Some(json!({"street_stats": {"Preflop": [["Host", 0.5, 50.0, 33.3, true, true]]}, "pot_by_street": {"Preflop": 10}})),
        ),
        "hand_end_empty_summary" => make_hand_end(&[1], 4, &[], Some(json!({}))),
        "stack_update" => {
            let mut m = make_stack_update(&[(0, 198), (1, 198), (2, 0)]);
            m.payload.insert("stacks".into(), json!({"0": 198, "1": 198.5, "2": 0}));
            m
        }
        "heartbeat" => make_heartbeat(),
        "heartbeat_ack" => make_heartbeat_ack(),
        "all_hole" => make_all_hole_cards(&[(0, v(&["Qc", "4d"])), (3, v(&["Ts", "6d"]))]),
        "board_snapshot" => make_board_snapshot("Flop", 1, &v(&["7c", "8d", "Qh"]), &v(&["a: Folds", "b: Calls $2"])),
        "interpretation" => make_hand_interpretation("Hand #1\n\u{2192} text", 1, json!({"Host": ["God Mode"]})),
        "interpretation_default" => make_hand_interpretation("t", 0, json!({})),
        "chat" => make_chat_message("Zoë", "hi \"there\" \\ \t"),
        other => panic!("unknown corpus message {other}"),
    }
}

#[test]
fn wire_corpus_identical() {
    let (mut n, mut bad) = (0, 0);
    let mut check = |ok: bool, what: String| {
        n += 1;
        if !ok {
            bad += 1;
            eprintln!("MISMATCH {what}");
        }
    };
    for r in corpus() {
        match r["k"].as_str().unwrap() {
            "msg" => {
                let name = r["name"].as_str().unwrap();
                check(build(name).to_json() == r["line"].as_str().unwrap(), format!("msg {name}"));
            }
            "type" => {
                let name = r["name"].as_str().unwrap();
                let mut p = serde_json::Map::new();
                p.insert("n".into(), json!(1));
                let mut m = Msg::new(name, p);
                m.sequence = json!(3);
                check(m.to_json() == r["line"].as_str().unwrap(), format!("type {name}"));
            }
            "types" => {
                let names: Vec<&str> = r["names"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
                check(names == TYPES.to_vec(), "type names and order".into());
            }
            "parse" => {
                let raw = r["raw"].as_str().unwrap();
                let got = Msg::from_json(raw);
                let ok = r["ok"].as_bool().unwrap();
                check(got.is_some() == ok && got.map(|m| m.to_json()) == r["line"].as_str().map(String::from), format!("parse {raw:?}"));
            }
            "pw" => {
                let pw = r["pw"].as_str().unwrap();
                check(password_hash(pw) == r["hash"].as_str().unwrap(), format!("pw {pw:?}"));
            }
            _ => {}
        }
    }
    eprintln!("net wire corpus: {n} checks, {bad} mismatches");
    assert!(n > 80);
    assert_eq!(bad, 0);
}

fn new_window(seed: u128) -> (Window, PyRandom) {
    let mut rng = PyRandom::new(seed);
    let mut table: Vec<(String, String)> = vec![("Host".into(), "human".into())];
    table.extend(make_random_bot_lineup(&mut rng).into_iter().map(|(n, s)| (n.to_string(), s.to_string())));
    let mut w = Window::new(table.iter().map(|(n, s)| Player::new(n, s)).collect());
    w.randomize_bots_enabled = false;
    w.fixes.tom_raise_level = false;
    w.fixes.tom_adapt = false;
    w.fixes.tom_pane = false;
    w.fixes.fixed_positions = false;
    w.fixes.ev_basis = false;
    w.fixes.advice_ev = false;
    w.fixes.god_all = false;
    w.fixes.guest_view = false;
    w.fixes.guest_follow = false;
    w.fixes.uncalled_pot = false;
    w.fixes.guest_leaves = false;
    w.fixes.aids_seen = false;
    (w, rng)
}

fn rust_host(seed: u128, port: u16, pw: &str, version: &str) -> Host {
    let (w, rng) = new_window(seed);
    let mut srv = Server::new("Table", 6, 0, "Host", version, pw);
    srv.set_heartbeat_ms(3_600_000);
    srv.record_wire = true;
    srv.start(port, Some("127.0.0.1")).expect("listen");
    Host::new(w, rng, srv)
}

fn hero_policy(host: &mut Host) {
    let owe = host.w.g.current_bet - host.w.g.players[0].bet_in_round;
    host.hero_act(if owe > 20 { 'f' } else { 'c' }, 0);
}

fn play(host: &mut Host, hands: usize, limit: Duration) -> usize {
    let t0 = Instant::now();
    let mut dealt = 0;
    loop {
        host.pump();
        assert!(t0.elapsed() < limit, "host stuck at hand {dealt}: {:?}", host.turn());
        match host.turn() {
            Turn::Hero => hero_policy(host),
            Turn::Bot(_) | Turn::NextCard => host.bot_go(),
            Turn::Guest(_) => std::thread::sleep(Duration::from_millis(1)),
            Turn::Local(_) => unreachable!("no local seats in the wire tests"),
            Turn::Over => {
                if dealt >= hands {
                    return dealt;
                }
                let r = host.deal();
                assert_eq!(r, Start::Dealt, "deal {} stacks {:?}", dealt + 1, host.w.g.players.iter().map(|p| p.stack).collect::<Vec<_>>());
                dealt += 1;
            }
        }
    }
}

fn wait_seated(host: &mut Host, t0: Instant) {
    while !host.w.network_seats.contains(&3) {
        host.pump();
        assert!(t0.elapsed() < Duration::from_secs(60), "guest never seated");
        std::thread::sleep(Duration::from_millis(2));
    }
    for _ in 0..30 {
        host.pump();
        std::thread::sleep(Duration::from_millis(3));
    }
}

fn types_of(lines: &[String]) -> std::collections::BTreeMap<String, usize> {
    let mut m = std::collections::BTreeMap::new();
    for l in lines {
        let t = serde_json::from_str::<Value>(l).unwrap()["type"].as_str().unwrap().to_string();
        *m.entry(t).or_insert(0) += 1;
    }
    m
}

#[test]
fn rust_host_python_guest_ten_hands() {
    if !have_py() {
        return;
    }
    let _g = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let (port, dir) = (free_port(), scratch("rh_pg"));
    let out = dir.join("guest.json");
    let mut host = rust_host(7, port, "", "");
    let mut child = py_cmd("net_guest_py.py", &[port.to_string(), s("Gus"), s("3"), s("10"), out.display().to_string()], &dir).spawn().unwrap();
    wait_seated(&mut host, Instant::now());
    let n = play(&mut host, 10, Duration::from_secs(120));
    for _ in 0..60 {
        host.pump();
        std::thread::sleep(Duration::from_millis(5));
    }
    child.wait().unwrap();
    let rec: Value = serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    let rx: Vec<String> = rec["rx"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
    let tx: Vec<String> = rec["tx"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
    let wire: Vec<String> = host.server.wire.iter().map(|(_, l)| l.clone()).collect();
    let mismatches = wire.iter().zip(rx.iter()).filter(|(a, b)| a != b).count();
    eprintln!("rust host -> python guest: {n} hands, {} lines sent, {} received, {mismatches} differ; {:?}", wire.len(), rx.len(), types_of(&rx));
    assert_eq!(n, 10);
    assert_eq!(rec["hands"].as_i64(), Some(10));
    assert_eq!(wire.len(), rx.len());
    assert_eq!(mismatches, 0);
    assert_eq!(types_of(&rx)["HAND_START"], 10);
    let last: Value = serde_json::from_str(rx.iter().rev().find(|l| l.contains("\"STACK_UPDATE\"")).unwrap()).unwrap();
    for (i, p) in host.w.g.players.iter().enumerate() {
        assert_eq!(last["payload"]["stacks"][i.to_string()].as_f64(), Some(p.stack as f64), "stack of seat {i}");
    }
    let total: i64 = host.w.g.players.iter().map(|p| p.stack).sum();
    assert_eq!(total, 6 * 200);
    assert!(tx.iter().any(|l| l.contains("CONNECT_REQUEST")) && tx.iter().any(|l| l.contains("PLAYER_ACTION")));
    host.server.stop();
}

fn connect_retry(g: &mut Client, port: u16) {
    let t0 = Instant::now();
    loop {
        if g.connect("127.0.0.1", port, 2000).is_ok() {
            return;
        }
        assert!(t0.elapsed() < Duration::from_secs(90), "python host never listened");
        std::thread::sleep(Duration::from_millis(250));
    }
}

fn rust_guest_at_python_host(seed: u32, hands: usize, tag: &str) -> (Vec<String>, Value, Vec<String>) {
    rust_guest_at_python_host_tom(seed, hands, tag, false)
}

fn rust_guest_at_python_host_tom(seed: u32, hands: usize, tag: &str, tom: bool) -> (Vec<String>, Value, Vec<String>) {
    let (port, dir) = (free_port(), scratch(tag));
    let out = dir.join("host.json");
    let mut cmd = py_cmd("net_host_py.py", &[port.to_string(), seed.to_string(), hands.to_string(), out.display().to_string()], &dir);
    if tom {
        cmd.env("SGW_NET_TOM", "1");
    }
    let mut child = cmd.spawn().unwrap();
    let mut c = Client::new("Gus", "", "");
    c.record_wire = true;
    connect_retry(&mut c, port);
    let mut g = Guest::new(c);
    let mut seated = false;
    let t0 = Instant::now();
    let mut lines: Vec<String> = vec![];
    while g.table.hands_ended < hands {
        assert!(t0.elapsed() < Duration::from_secs(180), "python host stuck");
        let evs = g.step(&mut caller);
        for e in &evs {
            if let ClientEvent::Connected(_) = e {
                if !seated {
                    g.client.request_seat(3);
                    seated = true;
                }
            }
            if let ClientEvent::Message(m) = e {
                lines.push(m.to_json().trim_end().to_string());
            }
            if let ClientEvent::Failed(why, _) = e {
                panic!("refused: {why}");
            }
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    child.wait().unwrap();
    let rec: Value = serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    let tx = g.client.wire.clone();
    (lines, rec, tx)
}

#[test]
fn python_host_rust_guest_ten_hands() {
    if !have_py() {
        return;
    }
    let _g = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let (rx, rec, tx) = rust_guest_at_python_host(11, 10, "ph_rg");
    let wire: Vec<String> = rec["wire"].as_array().unwrap().iter().map(|x| x["l"].as_str().unwrap().to_string()).collect();
    let expect: Vec<&String> = wire.iter().filter(|l| !l.contains("\"CONNECT_ACCEPT\"") && !l.contains("\"HEARTBEAT\"")).collect();
    let got: Vec<&String> = rx.iter().filter(|l| !l.contains("\"HEARTBEAT\"")).collect();
    let bad = expect.iter().zip(got.iter()).filter(|(a, b)| a != b).count();
    eprintln!("python host -> rust guest: {} lines from the host, {} received, {bad} differ; {:?}", expect.len(), got.len(), types_of(&rx));
    assert_eq!(expect.len(), got.len());
    assert_eq!(bad, 0, "parse + dump of the Rust client differs from the Python server's lines");
    assert_eq!(types_of(&rx)["HAND_START"], 10);
    assert!(tx.iter().any(|l| l.contains("\"seat_index\": 3")));
    let last: Value = serde_json::from_str(rx.iter().rev().find(|l| l.contains("\"STACK_UPDATE\"")).unwrap()).unwrap();
    for (i, st) in rec["stacks"].as_array().unwrap().iter().enumerate() {
        assert_eq!(last["payload"]["stacks"][i.to_string()].as_f64(), st.as_f64(), "stack of seat {i}");
    }
}

fn norm(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .filter(|l| !l.contains("\"HEARTBEAT\""))
        .map(|l| {
            let m: Value = serde_json::from_str(l).unwrap();
            poker::net::protocol::dumps(&m)
        })
        .collect()
}

#[test]
fn both_hosts_same_wire_for_the_same_seed() {
    same_seed_run(false);
}

#[test]
fn both_hosts_same_wire_with_theory_of_mind_advice() {
    same_seed_run(true);
}

fn same_seed_run(tom: bool) {
    if !have_py() {
        return;
    }
    let _g = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let hands = 10;
    let (py_rx, _rec, _) = rust_guest_at_python_host_tom(23, hands, if tom { "same_py_tom" } else { "same_py" }, tom);
    let (port, _dir) = (free_port(), scratch("same_rs"));
    let mut host = rust_host(23, port, "", "");
    let mut c = Client::new("Gus", "", "");
    c.connect("127.0.0.1", port, 2000).unwrap();
    let mut g = Guest::new(c);
    let mut rs_rx: Vec<String> = vec![];
    let mut seated = false;
    let t0 = Instant::now();
    let mut dealt = 0;
    loop {
        host.pump();
        for e in g.step(&mut caller) {
            if let ClientEvent::Connected(_) = e {
                if !seated {
                    g.client.request_seat(3);
                    seated = true;
                }
            }
            if let ClientEvent::Message(m) = e {
                rs_rx.push(m.to_json().trim_end().to_string());
            }
        }
        assert!(t0.elapsed() < Duration::from_secs(120));
        if !host.w.network_seats.contains(&3) {
            std::thread::sleep(Duration::from_millis(2));
            continue;
        }
        if dealt == 0 {
            for _ in 0..30 {
                host.pump();
                g.step(&mut caller).into_iter().for_each(|e| {
                    if let ClientEvent::Message(m) = e {
                        rs_rx.push(m.to_json().trim_end().to_string());
                    }
                });
                std::thread::sleep(Duration::from_millis(3));
            }
            if tom {
                host.toggle_tom(true);
            }
        }
        match host.turn() {
            Turn::Hero => hero_policy(&mut host),
            Turn::Bot(_) | Turn::NextCard => host.bot_go(),
            Turn::Guest(_) => std::thread::sleep(Duration::from_millis(1)),
            Turn::Local(_) => unreachable!("no local seats in the wire tests"),
            Turn::Over => {
                if dealt >= hands {
                    break;
                }
                let r = host.deal();
                assert_eq!(r, Start::Dealt, "deal {} stacks {:?}", dealt + 1, host.w.g.players.iter().map(|p| p.stack).collect::<Vec<_>>());
                dealt += 1;
            }
        }
    }
    for _ in 0..40 {
        host.pump();
        g.step(&mut caller).into_iter().for_each(|e| {
            if let ClientEvent::Message(m) = e {
                rs_rx.push(m.to_json().trim_end().to_string());
            }
        });
        std::thread::sleep(Duration::from_millis(3));
    }
    let (a, b) = (norm(&py_rx), norm(&rs_rx));
    let (ta, a): (Vec<String>, Vec<String>) = a.into_iter().partition(|l| l.contains("\"TOM_ADVICE\""));
    let (tb, b): (Vec<String>, Vec<String>) = b.into_iter().partition(|l| l.contains("\"TOM_ADVICE\""));
    eprintln!("TOM_ADVICE: python {} lines, rust {} lines, {} identical", ta.len(), tb.len(), ta.iter().zip(tb.iter()).filter(|(x, y)| x == y).count());
    if tom {
        assert!(!ta.is_empty(), "no TOM_ADVICE from the Python host");
    }
    if let Some(i) = ta.iter().zip(tb.iter()).position(|(x, y)| x != y) {
        eprintln!("TOM_ADVICE differs at {i}:\n py: {}\n rs: {}", ta[i], tb[i]);
        if i + 1 < ta.len() && i + 1 < tb.len() {
            eprintln!(" py+1: {}\n rs+1: {}", ta[i + 1], tb[i + 1]);
        }
    }
    assert_eq!(ta.len(), tb.len(), "TOM_ADVICE counts");
    assert!(ta == tb);
    let first = a.iter().zip(b.iter()).position(|(x, y)| x != y);
    let same = a.iter().zip(b.iter()).filter(|(x, y)| x == y).count();
    eprintln!("same seed 23, {hands} hands: python host {} lines, rust host {} lines, {same} identical, first difference {first:?}", a.len(), b.len());
    if let Some(i) = first {
        eprintln!("  py: {}\n  rs: {}", &a[i][..a[i].len().min(300)], &b[i][..b[i].len().min(300)]);
    }
    assert_eq!(a.len(), b.len());
    assert_eq!(first, None);
}

fn python_guest_result(port: u16, name: &str, pw: &str, ver: &str, tag: &str) -> Value {
    let dir = scratch(tag);
    let out = dir.join("g.json");
    let mut child = py_cmd("net_guest_py.py", &[port.to_string(), name.to_string(), s("-1"), s("1"), out.display().to_string(), pw.to_string(), ver.to_string(), s("8")], &dir).spawn().unwrap();
    child.wait().unwrap();
    serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap()
}

#[test]
fn refusals_rust_host_python_guest_and_rust_client_python_host() {
    if !have_py() {
        return;
    }
    let _g = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let port = free_port();
    let mut host = rust_host(3, port, "", "b1");
    let cases: [(&str, &str, &str, &str, bool, &str); 3] = [
        ("Ann", "", "b1", "ok", true, ""),
        ("ThirteenChars", "", "b1", "long", false, "name_too_long"),
        ("host", "", "b1", "taken", false, "name_taken"),
    ];
    let mut results = vec![];
    for (name, pw, ver, tag, want_ok, code) in cases {
        let (tx, rx) = std::sync::mpsc::channel();
        let (dirname, pwc, verc, namec) = (tag.to_string(), pw.to_string(), ver.to_string(), name.to_string());
        let h = std::thread::spawn(move || tx.send(python_guest_result(port, &namec, &pwc, &verc, &format!("rf_{dirname}"))).unwrap());
        let t0 = Instant::now();
        let r = loop {
            host.pump();
            if let Ok(r) = rx.try_recv() {
                break r;
            }
            assert!(t0.elapsed() < Duration::from_secs(60));
            std::thread::sleep(Duration::from_millis(2));
        };
        h.join().unwrap();
        let got_ok = r["connected"].as_bool().unwrap() && r["reject"].is_null();
        let got_code = r["reject"][1].as_str().unwrap_or("").to_string();
        eprintln!("  python guest {name:?} pw {pw:?} build {ver:?}: {} {:?}", if got_ok { "joined" } else { "refused" }, r["reject"]);
        assert_eq!(got_ok, want_ok, "{tag}");
        assert_eq!(got_code, code, "{tag}");
        results.push(r["reject"][0].as_str().unwrap_or("").to_string());
    }
    assert!(results[1].contains("Name is too long (13 chars); max is 12."));
    assert!(results[2].contains("Name 'host' is already in use. Taken: "));
    host.server.stop();

    let (port, dir) = (free_port(), scratch("rf_pyhost"));
    let out = dir.join("host.json");
    let mut child = py_cmd("net_host_py.py", &[port.to_string(), s("1"), s("1"), out.display().to_string(), s("6"), s("abc"), s("12")], &dir).spawn().unwrap();
    for (pw, want) in [("abc", "This table needs a password."), ("", "This table needs a password.")] {
        let mut c = Client::new("Rusty", "", pw);
        connect_retry(&mut c, port);
        let evs = c.poll_wait(5000);
        let failed = evs.iter().find_map(|e| if let ClientEvent::Failed(w, code) = e { Some((w.clone(), code.clone())) } else { None });
        eprintln!("  rust client pw {pw:?} at the python window: {failed:?}");
        let (w, code) = failed.expect("refused");
        assert_eq!(w, want);
        assert_eq!(code, "wrong_password");
    }
    child.wait().unwrap();
}

#[test]
fn server_seats_names_and_full_table() {
    let _g = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let mut srv = Server::new("T", 3, 0, "Host", "", "");
    let port = srv.start(0, Some("127.0.0.1")).unwrap();
    let mut cs: Vec<Client> = vec![];
    for n in ["A", "B"] {
        let mut c = Client::new(n, "", "");
        c.connect("127.0.0.1", port, 2000).unwrap();
        cs.push(c);
    }
    let t0 = Instant::now();
    let mut seats = vec![];
    while seats.len() < 2 && t0.elapsed() < Duration::from_secs(10) {
        for e in srv.poll() {
            if let ServerEvent::ClientConnected(..) = e {}
        }
        for (i, c) in cs.iter_mut().enumerate() {
            for e in c.poll() {
                if let ClientEvent::Connected(_) = e {
                    c.request_seat(1 + i);
                }
                if let ClientEvent::Message(m) = e {
                    if m.ty == "SEAT_CONFIRM" {
                        seats.push(m.int("seat_index", -1));
                    }
                }
            }
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    seats.sort();
    assert_eq!(seats, vec![1, 2]);
    assert_eq!(srv.free_seats(), 0);
    let mut c = Client::new("C", "", "");
    c.connect("127.0.0.1", port, 2000).unwrap();
    let t0 = Instant::now();
    let failed = loop {
        srv.poll();
        if let Some(f) = c.poll().into_iter().find_map(|e| if let ClientEvent::Failed(w, code) = e { Some((w, code)) } else { None }) {
            break f;
        }
        assert!(t0.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(2));
    };
    assert_eq!(failed, ("Table is full.".to_string(), "full".to_string()));
    srv.stop();
}
